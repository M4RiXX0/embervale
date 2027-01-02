//! Worker snapshot, visible faces, vertex lighting and index compression.
mod field;
use super::*;
use bevy::{asset::RenderAssetUsages, mesh::Indices, render::render_resource::PrimitiveTopology};
const N: usize = crate::textures::REPEAT;
// Below the daylight fade in terrain.wgsl. Align the split with patch rows
// so a merged wall cannot straddle the two independently culled volumes.
const DEEP: i32 = -68;

pub(crate) struct TerrainLayers {
    pub surface: Mesh,
    pub deep: Option<Mesh>,
    pub field: Option<Mesh>,
    pub slabs: Box<[bevy::camera::primitives::Aabb]>,
}

#[derive(Default)]
struct Buffers {
    positions: Vec<[f32; 3]>,
    normals: Vec<[i8; 4]>,
    colors: Vec<[u8; 4]>,
    uvs: Vec<[u16; 2]>,
    indices: Vec<u32>,
}

fn axis_normal(n: IVec3) -> [i8; 4] {
    [n.x as i8 * 127, n.y as i8 * 127, n.z as i8 * 127, 0]
}

fn packed_normal(n: Vec3) -> [i8; 4] {
    let v = (n * 127.).round();
    [v.x as i8, v.y as i8, v.z as i8, 0]
}

// Normalized atlas coordinates match forward and depth passes. Even on
// a 4096 px atlas the quantization error is below 1/30 of a texel.
fn packed_uv(uv: [f32; 2]) -> [u16; 2] {
    uv.map(|v| (v * 65535. + 0.5) as u16)
}

pub(crate) fn panel_mesh(block: Block, right: bool, held: bool) -> Mesh {
    let mut buffers = Buffers::new(480);
    let center = Vec3::new(0.5, if block.door() { 1. } else { 0.5 }, 0.5);
    pieces::panel(block, right, |piece| buffers.part(-center, piece));
    if held {
        let scale = if block.door() { 0.56 } else { 1. };
        for p in &mut buffers.positions {
            *p = (Vec3::from_array(*p) * scale + 0.5).to_array();
        }
    }
    buffers.finish()
}

impl Buffers {
    fn part(&mut self, offset: Vec3, piece: pieces::Part) {
        let size = piece.bounds.max - piece.bounds.min;
        let offset = offset + piece.bounds.min;
        for &(normal, corner, u, v) in &FACES {
            let axis = if normal.x != 0 {
                0
            } else if normal.y != 0 {
                1
            } else {
                2
            };
            let tile = piece.face(axis);
            let start = self.positions.len() as u32;
            let uv = tile.beam_uv((v * size).length(), (u * size).length());
            let [r, g, b] = piece.tint;
            for (point, texel) in [corner, corner + u, corner + u + v, corner + v]
                .into_iter()
                .zip(uv)
            {
                self.positions.push((offset + point * size).to_array());
                self.normals.push(axis_normal(normal));
                self.colors.push([r, g, b, 255]);
                self.uvs.push(packed_uv(texel));
            }
            self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
        }
    }

    fn new(vertices: usize) -> Self {
        Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            colors: Vec::with_capacity(vertices),
            uvs: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(vertices * 3 / 2),
        }
    }

    fn finish(self) -> Mesh {
        use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
        use bevy::render::render_resource::VertexFormat;
        let indices = compact_indices(self.indices, self.positions.len());
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        if !self.normals.is_empty() || self.positions.is_empty() {
            mesh.insert_attribute(
                MeshVertexAttribute {
                    format: VertexFormat::Snorm8x4,
                    ..Mesh::ATTRIBUTE_NORMAL
                },
                VertexAttributeValues::Snorm8x4(self.normals),
            );
        }
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(
                MeshVertexAttribute {
                    format: VertexFormat::Unorm8x4,
                    ..Mesh::ATTRIBUTE_COLOR
                },
                VertexAttributeValues::Unorm8x4(self.colors),
            )
            .with_inserted_attribute(
                MeshVertexAttribute {
                    format: VertexFormat::Unorm16x2,
                    ..Mesh::ATTRIBUTE_UV_0
                },
                VertexAttributeValues::Unorm16x2(self.uvs),
            )
            .with_inserted_indices(indices)
    }
}

// Sparse list of occupied 4x4 masks. The dense lookup only stores indices.
struct Patch {
    key: usize,
    face: usize,
    origin: IVec3,
    tiles: [Option<Tile>; N * N],
}
#[derive(Default)]
struct Patches {
    lookup: Vec<u32>,
    list: Vec<Patch>,
}
thread_local! {
    // Keep scratch space on the worker; no references to the world or mesh escape.
    static PATCHES: std::cell::RefCell<Patches> = std::cell::RefCell::default();
}
impl Patches {
    fn add<const SIDE: i32>(&mut self, face: usize, p: IVec3, tile: Tile) {
        let side = SIDE as usize;
        let x = p.x.rem_euclid(SIDE) as usize;
        let z = p.z.rem_euclid(SIDE) as usize;
        let y = (p.y - MIN_Y) as usize;
        let height = (MAX_Y - MIN_Y + 1) as usize;
        let rows = height.div_ceil(N);
        let cols = side / N;
        let plane = side * cols * rows;
        // Coordinates follow the signed U,V axes in the face table below.
        let (slice, a, b) = match face {
            0 => (x, y, z),
            1 => (x, y, side - 1 - z),
            2 => (y, x, side - 1 - z),
            3 => (y, x, z),
            4 => (z, y, side - 1 - x),
            _ => (z, y, x),
        };
        let row_count = if matches!(face, 2 | 3) { cols } else { rows };
        let key = face * plane + (slice * row_count + a / N) * cols + b / N;
        if self.lookup.len() < 6 * plane {
            self.lookup.resize(6 * plane, 0);
        }
        let entry = &mut self.lookup[key];
        let i = a % N;
        let j = b % N;
        if *entry == 0 {
            let (_, _, u, v) = FACES[face];
            self.list.push(Patch {
                key,
                face,
                origin: p - u.as_ivec3() * i as i32 - v.as_ivec3() * j as i32,
                tiles: [None; N * N],
            });
            *entry = self.list.len() as u32;
        }
        self.list[*entry as usize - 1].tiles[i * N + j] = Some(tile);
    }
}
// One bit per height, including MAX_Y. Only opaque blocks cast corner shadows.
#[derive(Default)]
struct Occlusion([u64; ((MAX_Y - MIN_Y + 1) as usize).div_ceil(64)]);
impl Occlusion {
    fn new(
        column: &Column,
        edits: Option<&std::collections::BTreeMap<i32, Option<Block>>>,
    ) -> Self {
        let mut mask = Self::default();
        if let Some(h) = column.height {
            let top = (h - MIN_Y) as usize;
            mask.0[..top / 64].fill(u64::MAX);
            mask.0[top / 64] = u64::MAX >> (63 - top % 64);
        }
        for (bits, air) in mask.0.iter_mut().zip(column.caves.air) {
            *bits &= !air;
        }
        // Column::block prefers ground, then the first feature at a given height.
        for &(y, block) in column.features.iter().rev() {
            if column.height.is_none_or(|h| y > h) {
                mask.set(y, Some(block));
            }
        }
        if let Some(edits) = edits {
            for (&y, &block) in edits {
                mask.set(y, block);
            }
        }
        mask
    }
    fn set(&mut self, y: i32, block: Option<Block>) {
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return;
        }
        let i = (y - MIN_Y) as usize;
        let bit = 1u64 << (i % 64);
        if block.is_some_and(|b| b.solid() && !b.leaf() && !b.fire() && !b.hinged()) {
            self.0[i / 64] |= bit;
        } else {
            self.0[i / 64] &= !bit;
        }
    }
    fn contains(&self, y: i32) -> bool {
        let i = (y - MIN_Y) as usize;
        i <= (MAX_Y - MIN_Y) as usize && self.0[i / 64] & (1u64 << (i % 64)) != 0
    }
}
impl Patch {
    fn rectangles(mut self, mut emit: impl FnMut(Vec3, Vec3, Vec3, Tile, usize, usize)) {
        let (_, corner, u, v) = FACES[self.face];
        for i in 0..N {
            for j in 0..N {
                let Some(tile) = self.tiles[i * N + j] else {
                    continue;
                };
                let mut w = 1;
                while j + w < N && self.tiles[i * N + j + w] == Some(tile) {
                    w += 1;
                }
                let mut h = 1;
                while i + h < N
                    && self.tiles[(i + h) * N + j..(i + h) * N + j + w]
                        .iter()
                        .all(|&t| t == Some(tile))
                {
                    h += 1;
                }
                for row in i..i + h {
                    self.tiles[row * N + j..row * N + j + w].fill(None);
                }
                emit(
                    self.origin.as_vec3() + corner + u * i as f32 + v * j as f32,
                    u * h as f32,
                    v * w as f32,
                    tile,
                    h,
                    w,
                );
            }
        }
    }
}
// u cross v points outwards; vertices are counter-clockwise from outside.
const FACES: [(IVec3, Vec3, Vec3, Vec3); 6] = [
    (IVec3::X, Vec3::new(1., 0., 0.), Vec3::Y, Vec3::Z),
    (IVec3::NEG_X, Vec3::new(0., 0., 1.), Vec3::Y, Vec3::NEG_Z),
    (IVec3::Y, Vec3::new(0., 1., 1.), Vec3::X, Vec3::NEG_Z),
    (IVec3::NEG_Y, Vec3::ZERO, Vec3::X, Vec3::Z),
    (IVec3::Z, Vec3::new(1., 0., 1.), Vec3::Y, Vec3::NEG_X),
    (IVec3::NEG_Z, Vec3::ZERO, Vec3::Y, Vec3::X),
];
// Each block is a straight square beam. A bark-covered shoulder closes a step.
struct Limb {
    bottom: Vec3,
    top: Vec3,
    radius: f32,
    shoulder: bool,
    caps: [bool; 2],
}
impl Hitbox {
    pub(crate) fn placed(cell: IVec3, block: Block) -> Self {
        if block.fallen() {
            // Adjacent logs only affect the end caps, not the occupied volume.
            Limb::at(cell, block, |_| None).bounds()
        } else {
            let mut bounds = Self::cube(cell);
            if block.fire() {
                bounds.max.y = bounds.min.y + fire::height(block);
            }
            bounds
        }
    }
}

impl Limb {
    fn bounds(&self) -> Hitbox {
        let axis = self.top - self.bottom;
        let padding = Vec3::select(axis.cmpeq(Vec3::ZERO), Vec3::splat(self.radius), Vec3::ZERO);
        Hitbox {
            min: self.bottom.min(self.top) - padding,
            max: self.bottom.max(self.top) + padding,
        }
    }

    fn at(p: IVec3, b: Block, get: impl Fn(IVec3) -> Option<Block>) -> Self {
        let center = p.as_vec3() + Vec3::splat(0.5);
        let same = |q| get(q) == Some(b);
        if b.fallen() {
            let axis = if b == Block::FallenX {
                IVec3::X
            } else {
                IVec3::Z
            };
            let mid = center - Vec3::Y * 0.17;
            return Self {
                bottom: mid - axis.as_vec3() * 0.5,
                top: mid + axis.as_vec3() * 0.5,
                radius: 0.33,
                shoulder: false,
                caps: [!same(p - axis), !same(p + axis)],
            };
        }
        let below = same(p - IVec3::Y);
        let above = same(p + IVec3::Y);
        // Half-widths in bark texels, starting at the crown. The last two
        // entries match so tall trunks don't get false shoulders at the scan limit.
        let widths = if b == Block::Birch {
            [4, 6, 8, 8, 10, 10, 10]
        } else {
            [4, 6, 8, 10, 10, 13, 13]
        };
        let remaining = (1..widths.len())
            .take_while(|&i| same(p + IVec3::Y * i as i32))
            .count();
        // A single wider foot keeps the first step below the lowest branches.
        let foot = !below && remaining >= 4;
        let half_width = widths[remaining] + if foot { 2 } else { 0 };
        Self {
            bottom: center - Vec3::Y * 0.5,
            top: center + Vec3::Y * 0.5,
            radius: half_width as f32 / 32.,
            shoulder: above && half_width > widths[remaining - 1],
            caps: [!below, !above],
        }
    }
    fn faces_at(
        p: IVec3,
        b: Block,
        get: impl Fn(IVec3) -> Option<Block>,
        mut emit: impl FnMut([Vec3; 4], Tile),
    ) {
        Self::parts_at(p, b, get, |limb| limb.beam(b, &mut emit));
    }
    fn parts_at(
        p: IVec3,
        b: Block,
        get: impl Fn(IVec3) -> Option<Block>,
        mut emit: impl FnMut(Self),
    ) {
        if b.log() && get(p + IVec3::Y) != Some(b) && get(p - IVec3::Y) != Some(b) {
            let center = p.as_vec3() + Vec3::splat(0.5);
            let dirs = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
            if dirs.iter().any(|&d| get(p + d) == Some(b)) {
                // Meet the other half at the voxel boundary. Shorter, thinner
                // twigs extend into the crown instead of ending in mid-air.
                for d in dirs.into_iter().chain([IVec3::Y]) {
                    let Some(other) = get(p + d) else { continue };
                    let twig = other.leaf();
                    if !twig && other != b {
                        continue;
                    }
                    let axis = d.as_vec3();
                    let trunk = !twig
                        && (get(p + d + IVec3::Y) == Some(b) || get(p + d - IVec3::Y) == Some(b));
                    let length = if trunk {
                        1.
                    } else if twig {
                        0.64
                    } else {
                        0.5
                    };
                    let radius = if trunk {
                        0.15
                    } else if twig {
                        0.065
                    } else {
                        0.105
                    };
                    emit(Self {
                        bottom: center - axis * radius,
                        top: center + axis * length,
                        radius,
                        shoulder: false,
                        caps: [get(p - d) != Some(b), twig],
                    });
                }
                return;
            }
        }
        emit(Self::at(p, b, get));
    }
    fn beam(&self, b: Block, emit: &mut impl FnMut([Vec3; 4], Tile)) {
        let axis = (self.top - self.bottom).normalize();
        let u = if axis.y.abs() > 0.95 {
            Vec3::X
        } else {
            axis.cross(Vec3::Y).normalize()
        };
        let v = axis.cross(u);
        let ring = |center: Vec3, r: f32| [-u - v, u - v, u + v, -u + v].map(|d| center + d * r);
        let lo = ring(self.bottom, self.radius);
        let hi = ring(self.top, self.radius);
        let bark = if b.fallen() {
            Tile::LogSide
        } else {
            b.tile(IVec3::X)
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            emit([lo[j], hi[j], hi[i], lo[i]], bark);
        }
        if self.caps[0] {
            emit([lo[3], lo[2], lo[1], lo[0]], Tile::LogTop);
        }
        if self.caps[1] {
            emit(hi, Tile::LogTop);
        } else if self.shoulder {
            emit(hi, bark);
        }
    }
}
#[test]
fn trunks_step_only_at_closed_block_boundaries() {
    for b in [Block::Wood, Block::Birch, Block::Spruce] {
        let mut previous = None;
        let mut steps = 0;
        for y in (0..11).rev() {
            let limb = Limb::at(IVec3::Y * y, b, |p| (0..11).contains(&p.y).then_some(b));
            let mut closed = false;
            limb.beam(b, &mut |points, tile| {
                if points.iter().all(|p| p.y == (y + 1) as f32) {
                    closed = true;
                    assert_eq!(tile == Tile::LogTop, y == 10);
                } else if tile != Tile::LogTop {
                    assert_eq!(points[0].xz(), points[1].xz());
                }
            });
            if let Some(above) = previous {
                assert!(limb.radius >= above);
                assert_eq!(closed, limb.radius > above);
                steps += usize::from(closed);
            }
            previous = Some(limb.radius);
        }
        assert!(steps >= 3);
    }
}
#[test]
fn square_branches_turn_up_without_diagonal_edges() {
    for dir in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
        let mut high = 0.0_f32;
        let mut length = 0.0_f32;
        Limb::faces_at(
            dir,
            Block::Wood,
            |p| {
                if p == IVec3::ZERO || p == dir {
                    Some(Block::Wood)
                } else if p == dir + IVec3::Y || p == dir * 2 {
                    Some(Block::Leaves)
                } else {
                    None
                }
            },
            |points, _| {
                for i in 0..4 {
                    let edge = points[i] - points[(i + 1) % 4];
                    assert_eq!(
                        edge.abs().cmpgt(Vec3::splat(1e-5)).bitmask().count_ones(),
                        1
                    );
                    high = high.max(points[i].y);
                    length = length.max((points[i] - Vec3::splat(0.5)).dot(dir.as_vec3()));
                }
            },
        );
        assert!(high > 1. && length > 1.5);
    }
}
impl World {
    pub(crate) fn shaped(&self, p: IVec3, b: Block) -> bool {
        if b.fallen() {
            return true;
        }
        if !b.log() {
            return false;
        }
        let Some(q) = self.settings.canonical(p) else {
            return false;
        };
        self.forest.owned.contains_key(&q)
            || (self.seed.is_some()
                && !self
                    .edits
                    .get(&q.xz())
                    .is_some_and(|e| e.contains_key(&q.y)))
    }

    // Beams are axis-aligned. Use the same dimensions as the mesh, including
    // the section of a horizontal branch that runs into a narrow trunk.
    pub(super) fn wood_boxes(&self, cell: IVec3, block: Block, mut emit: impl FnMut(Hitbox)) {
        if block.fallen() {
            emit(Hitbox::placed(cell, block));
            return;
        }
        let get = |q| self.block(q).filter(|&b| b.leaf() || self.shaped(q, b));
        let cube = Hitbox::cube(cell);
        let mut add = |part: Limb| {
            let bounds = part.bounds();
            let min = bounds.min.max(cube.min);
            let max = bounds.max.min(cube.max);
            if min.cmplt(max).all() {
                emit(Hitbox { min, max });
            }
        };
        Limb::parts_at(cell, block, get, &mut add);
        if get(cell - IVec3::Y) == Some(block) || get(cell + IVec3::Y) == Some(block) {
            for dir in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
                let q = cell + dir;
                if get(q) == Some(block)
                    && get(q - IVec3::Y) != Some(block)
                    && get(q + IVec3::Y) != Some(block)
                {
                    Limb::parts_at(q, block, get, &mut add);
                }
            }
        }
    }

    /// Workers need only the edited columns in the chunk and its one-cell AO halo.
    /// Keep the canonical keys: partial chunks can cross a wrapped seam.
    pub fn mesh_snapshot(&self, chunk: IVec2) -> Self {
        let mut copy = Self {
            seed: self.seed,
            settings: self.settings,
            ..default()
        };
        if self.edits.is_empty() {
            return copy;
        }
        let origin = chunk * CHUNK;
        // Away from seams, scanning a few edited columns costs less than 324 lookups.
        let lo = origin - IVec2::ONE;
        let hi = origin + IVec2::splat(CHUNK);
        if self.edits.capacity() < ((CHUNK + 2) * (CHUNK + 2)) as usize
            && lo.min_element() >= -self.settings.radius
            && hi.max_element() < self.settings.radius
        {
            copy.edits.extend(
                self.edits
                    .iter()
                    .filter(|(p, _)| p.cmpge(lo).all() && p.cmple(hi).all())
                    .map(|(&p, e)| (p, e.clone())),
            );
        } else {
            for x in origin.x - 1..=origin.x + CHUNK {
                for z in origin.y - 1..=origin.y + CHUNK {
                    if let Some(q) = self.settings.canonical(IVec3::new(x, 0, z))
                        && let Some(edits) = self.edits.get(&q.xz())
                    {
                        copy.edits.insert(q.xz(), edits.clone());
                    }
                }
            }
        }
        if !self.forest.owned.is_empty() || !self.fixtures.is_empty() {
            for (&q, e) in &copy.edits {
                for (&y, b) in e {
                    if b.is_some_and(Block::chest) {
                        let p = IVec3::new(q.x, y, q.y);
                        if let Some(&pose) = self.fixtures.get(&p) {
                            copy.fixtures.insert(p, pose);
                        }
                    }
                    if b.is_some_and(Block::log) {
                        let p = IVec3::new(q.x, y, q.y);
                        if let Some(&owner) = self.forest.owned.get(&p) {
                            copy.forest.owned.insert(p, owner);
                        }
                    }
                }
            }
        }
        copy
    }
    pub fn mesh(&self, chunk: IVec2) -> Mesh {
        self.mesh_with_side::<CHUNK>(chunk)
    }
    pub(super) fn mesh_with_side<const SIDE: i32>(&self, chunk: IVec2) -> Mesh {
        self.build_mesh::<SIDE>(chunk, false)
    }
    pub(crate) fn build_mesh<const SIDE: i32>(&self, chunk: IVec2, distant: bool) -> Mesh {
        PATCHES.with_borrow_mut(|patches| {
            self.mesh_into::<SIDE>(chunk, distant, false, patches)
                .surface
        })
    }
    pub(crate) fn terrain_layers(&self, chunk: IVec2, distant: bool) -> TerrainLayers {
        PATCHES.with_borrow_mut(|patches| self.mesh_into::<CHUNK>(chunk, distant, true, patches))
    }
    /// Called on a worker snapshot including the complete one-cell halo.
    /// Only unedited procedural meshes can be shared across sessions.
    pub(crate) fn pristine_seed(&self) -> Option<u32> {
        self.seed
            .filter(|_| self.edits.is_empty() && self.forest.owned.is_empty())
    }
    fn mesh_into<const SIDE: i32>(
        &self,
        chunk: IVec2,
        distant: bool,
        split: bool,
        patches: &mut Patches,
    ) -> TerrainLayers {
        let mut surface = Buffers::new((SIDE * SIDE * if distant { 4 } else { 12 }) as usize);
        let mut underground = Buffers::default();
        let mut plants = Buffers::default();
        let faces = FACES;
        // A one-cell halo supplies face visibility and corner AO across seams.
        let start_col = chunk * SIDE;
        let stride = SIDE + 2;
        let mut columns: Vec<_> = (0..stride * stride)
            .map(|i| {
                let q = start_col + IVec2::new(i % stride, i / stride) - IVec2::ONE;
                let pos = self.settings.canonical(IVec3::new(q.x, 0, q.y))?.xz();
                Some((
                    self.seed.map_or_else(Column::default, |seed| {
                        let mut col = self.cached_ground(seed, pos);
                        self.carve(&mut col, seed, pos);
                        col
                    }),
                    self.edits.get(&pos),
                ))
            })
            .collect();
        // Scatter each tree into the halo once, in the same root order as column().
        if let Some(seed) = self.seed {
            let base = start_col - IVec2::ONE;
            for x in -REACH..stride + REACH {
                for z in -REACH..stride + REACH {
                    let Some(h) = self.tree(seed, base + IVec2::new(x, z)) else {
                        continue;
                    };
                    for u in (x - REACH).max(0)..=(x + REACH).min(stride - 1) {
                        for v in (z - REACH).max(0)..=(z + REACH).min(stride - 1) {
                            if in_crown(u - x, v - z)
                                && let Some((c, _)) = &mut columns[(u + v * stride) as usize]
                            {
                                forest_column(c, h.0, h.1, u - x, v - z, distant);
                            }
                        }
                    }
                }
            }
            // Scatter only on owned cells. Non-solid plants never contribute
            // to neighbouring AO, and the halo is never emitted.
            for (i, col) in columns.iter_mut().enumerate() {
                let Some((c, _)) = col else { continue };
                let q = base + IVec2::new(i as i32 % stride, i as i32 / stride);
                if (q - start_col).min_element() < 0
                    || (q - start_col).max_element() >= SIDE
                    || q.min_element() < -self.settings.radius
                    || q.max_element() >= self.settings.radius
                {
                    continue;
                }
                self.scatter(c, seed, q);
            }
        }
        let index = |q: IVec2| {
            let v = q - start_col + IVec2::ONE;
            (v.x + stride * v.y) as usize
        };
        let get = |p: IVec3| {
            if !(MIN_Y..=MAX_Y).contains(&p.y) {
                return None;
            }
            let (c, e) = columns[index(p.xz())].as_ref()?;
            e.and_then(|m| m.get(&p.y))
                .copied()
                .unwrap_or_else(|| c.block(p.y))
        };
        // Use the same corner tint for adjacent faces and neighbouring chunks.
        let pigment = |tile: Tile, point: Vec3, shade: u8| {
            if !matches!(tile, Tile::GrassTop | Tile::GrassSide | Tile::Dirt) {
                return [shade, shade, shade, 255];
            }
            let q = point.as_ivec3().xz();
            let mut sum = [0u16; 3];
            for d in [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE] {
                let tint = columns[index(q - d)]
                    .as_ref()
                    .map_or([255; 3], |(col, _)| match tile {
                        Tile::Dirt => col.biome.soil_tint(),
                        Tile::GrassSide => {
                            let soil = col.biome.soil_tint();
                            let grass = col.biome.grass_tint();
                            std::array::from_fn(|i| {
                                ((u16::from(soil[i]) * 2 + u16::from(grass[i])) / 3) as u8
                            })
                        }
                        _ => col.biome.grass_tint(),
                    });
                for (value, t) in sum.iter_mut().zip(tint) {
                    *value += u16::from(t);
                }
            }
            let rgb = sum.map(|v| ((v + 2) / 4) as u8);
            let [r, g, b] = rgb.map(|c| ((c as u16 * shade as u16 + 127) / 255) as u8);
            [r, g, b, 255]
        };
        let shaped = |p, b| self.shaped(p, b);
        // Far faces merge across AO boundaries. Don't build occlusion masks there.
        let masks: Vec<_> = columns
            .iter()
            .take(if distant { 0 } else { columns.len() })
            .map(|column| {
                column
                    .as_ref()
                    .map_or_else(Occlusion::default, |(c, e)| Occlusion::new(c, *e))
            })
            .collect();
        let opaque = |p: IVec3| masks[index(p.xz())].contains(p.y);
        let mut emit_face = |buffers: &mut Buffers, p: IVec3, face: usize, block: Block| {
            let Buffers {
                positions,
                normals,
                colors,
                uvs,
                indices,
            } = buffers;
            let (normal, corner, u, v) = FACES[face];
            let tile = block.tile(normal);
            if block.chest() {
                let root = self.fixture_root(p, block).unwrap_or(p);
                let facing = self
                    .fixtures
                    .get(&root)
                    .map(|pose| pose.facing)
                    .unwrap_or_default();
                let start = positions.len() as u32;
                let shade = if distant {
                    [255; 4]
                } else {
                    face_light(opaque, p + normal, u.as_ivec3(), v.as_ivec3())
                };
                for (i, d) in [corner, corner + u, corner + u + v, corner + v]
                    .into_iter()
                    .enumerate()
                {
                    let (tile, [s, t]) = facing.chest_uv(block, p != root, normal, d);
                    positions.push((p.as_vec3() + d).to_array());
                    normals.push(axis_normal(normal));
                    colors.push([shade[i], shade[i], shade[i], 255]);
                    uvs.push(packed_uv(tile.at(s, t)));
                }
                indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
                return;
            }
            if distant {
                patches.add::<SIDE>(face, p, tile);
                return;
            }
            let brightness = face_light(opaque, p + normal, u.as_ivec3(), v.as_ivec3());
            if brightness == [255; 4] {
                patches.add::<SIDE>(face, p, tile);
                return;
            }
            let start = positions.len() as u32;
            let uv = tile.packed_patch(1, 1);
            for (index, local) in [corner, corner + u, corner + u + v, corner + v]
                .into_iter()
                .enumerate()
            {
                positions.push((p.as_vec3() + local).to_array());
                normals.push(axis_normal(normal));
                let shade = brightness[index];
                colors.push(pigment(tile, p.as_vec3() + local, shade));
                uvs.push(uv[index]);
            }
            // Choose the diagonal that reduces interpolation artifacts in voxel AO.
            let face_indices = if u16::from(brightness[0]) + u16::from(brightness[2])
                > u16::from(brightness[1]) + u16::from(brightness[3])
            {
                [0, 1, 3, 1, 2, 3]
            } else {
                [0, 1, 2, 0, 2, 3]
            };
            indices.extend(face_indices.map(|index| start + index));
        };
        let empty = caves::Air::default();
        let mut candidates = Vec::new();
        // Partial edge chunks own only canonical cells, even in a wrapping world.
        let r = self.settings.radius;
        for x in start_col.x.max(-r)..(start_col.x + SIDE).min(r) {
            for z in start_col.y.max(-r)..(start_col.y + SIDE).min(r) {
                let q = IVec2::new(x, z);
                let (col, _) = columns[index(q)].as_ref().unwrap();
                candidates.clear();
                let mut low = col.height.unwrap_or(SEA);
                let mut sides = [&empty; 4];
                for (i, d) in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y, IVec2::ZERO]
                    .into_iter()
                    .enumerate()
                {
                    if let Some((other, edits)) = &columns[index(q + d)] {
                        if let Some(h) = other.height {
                            low = low.min(h + 1);
                        }
                        if i < 4 {
                            sides[i] = &other.caves.air;
                        }
                        if let Some(e) = edits {
                            for &y in e.keys() {
                                candidates.push(y);
                                if d == IVec2::ZERO {
                                    candidates.extend([y - 1, y + 1]);
                                }
                            }
                        }
                    }
                }
                if col.height.is_some() {
                    if candidates.is_empty() {
                        col.caves.walls(sides, low, |y, face| {
                            let block = col.block(y).expect("solid cave wall");
                            let buffers = if split && y < DEEP {
                                &mut underground
                            } else {
                                &mut surface
                            };
                            emit_face(buffers, IVec3::new(x, y, z), face, block);
                        });
                    } else {
                        // An edit can expose any face or replace a cave with a non-cube.
                        let all = std::array::from_fn(|i| {
                            sides[0][i] | sides[1][i] | sides[2][i] | sides[3][i]
                        });
                        col.caves.faces(all, &mut candidates);
                    }
                }
                if let Some(h) = col.height {
                    candidates.extend(low..=h);
                }
                candidates.extend(col.features.iter().map(|t| t.0));
                candidates.sort_unstable();
                candidates.dedup();
                for &y in &candidates {
                    let p = IVec3::new(x, y, z);
                    let Some(block) = get(p) else { continue };
                    let buffers = if split && y < DEEP {
                        &mut underground
                    } else {
                        &mut surface
                    };
                    if block.hinged() {
                        continue;
                    }
                    if block.fire() {
                        fire::pieces(block, |piece| buffers.part(p.as_vec3(), piece));
                        continue;
                    }
                    if shaped(p, block) {
                        let Buffers {
                            positions,
                            normals,
                            colors,
                            uvs,
                            indices,
                        } = buffers;
                        Limb::faces_at(
                            p,
                            block,
                            |q| get(q).filter(|&b| b.leaf() || shaped(q, b)),
                            |points, tile| {
                                let normal = (points[1] - points[0])
                                    .cross(points[2] - points[0])
                                    .normalize();
                                let start = positions.len() as u32;
                                let uv = tile.beam_uv(
                                    points[0].distance(points[3]),
                                    points[0].distance(points[1]),
                                );
                                for (point, coords) in points.into_iter().zip(uv) {
                                    positions.push(point.to_array());
                                    normals.push(packed_normal(normal));
                                    uvs.push(packed_uv(coords));
                                    colors.push([255; 4]);
                                }
                                indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
                            },
                        );
                        continue;
                    }
                    if !block.solid() {
                        if (!distant || !block.flora() && self.edits.contains_key(&q))
                            && let Some(parts) = pieces::forage(block)
                        {
                            for &piece in parts {
                                buffers.part(p.as_vec3(), piece);
                            }
                            continue;
                        }
                        if let Some(seed) = self.seed {
                            if block.flora() || block == Block::Tuft || block.sapling() {
                                let target = if split { &mut plants } else { buffers };
                                target.plant(
                                    (p, self.plant_size(p, block)),
                                    block,
                                    col.biome,
                                    seed,
                                    distant,
                                    split,
                                );
                                continue;
                            }
                            if distant && !self.edits.contains_key(&q) {
                                // Loose stones and twigs are only a few texels at this scale.
                                continue;
                            }
                        }
                        let Buffers {
                            positions,
                            normals,
                            colors,
                            uvs,
                            indices,
                        } = buffers;
                        // Crossed cutouts share the chunk mesh, with a low, flat twig on the ground.
                        let center = p.as_vec3() + Vec3::new(0.5, 0., 0.5);
                        let size = if self.seed.is_none() {
                            Vec3::ONE
                        } else {
                            block.bounds()
                        };
                        let flat = block == Block::Stick && self.seed.is_some();
                        for sign in [-1., 1.] {
                            let (up, across, origin) = if flat {
                                if sign < 0. {
                                    continue;
                                }
                                let (up, across) = self.stick_axes(p);
                                (up, across, center + Vec3::Y * STICK_HEIGHT)
                            } else {
                                (
                                    Vec3::Y * size.y,
                                    Vec3::new(size.x, 0., sign * size.z),
                                    center + Vec3::Y * size.y * 0.5,
                                )
                            };
                            let start = positions.len() as u32;
                            for (i, d) in [-up - across, up - across, up + across, -up + across]
                                .into_iter()
                                .enumerate()
                            {
                                positions.push((origin + d * 0.5).to_array());
                                normals.push(axis_normal(IVec3::Y));
                                uvs.push(packed_uv(block.tile(IVec3::Y).uv(i)));
                                let tint =
                                    if matches!(block, Block::Tuft | Block::Fern | Block::Bush) {
                                        col.biome.grass_tint()
                                    } else {
                                        [255; 3]
                                    };
                                colors.push([tint[0], tint[1], tint[2], 255]);
                            }
                            indices.extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| start + i));
                        }
                        continue;
                    }
                    for (face, &(normal, _, u, v)) in faces.iter().enumerate() {
                        if y == MIN_Y && normal == IVec3::NEG_Y {
                            continue;
                        }
                        let Some((adjacent, edits)) = &columns[index(q + normal.xz())] else {
                            continue;
                        };
                        // Natural ground is solid unless carved. Skip resolving the
                        // rock type and its strata for each of the hidden faces.
                        let ny = y + normal.y;
                        let neighbor = if let Some(edit) = edits.and_then(|m| m.get(&ny)) {
                            *edit
                        } else if adjacent.height.is_some_and(|h| ny <= h) {
                            if !adjacent.caves.contains(ny) {
                                continue;
                            }
                            None
                        } else if ny > MAX_Y {
                            None
                        } else {
                            adjacent.block(ny)
                        };
                        if neighbor.is_some_and(|b| {
                            b.solid()
                                && !b.fire()
                                && !b.hinged()
                                && !shaped(p + normal, b)
                                && (!b.leaf() || block.leaf())
                        }) {
                            continue;
                        }
                        // A slanted cutout breaks the outer silhouette of near leaves.
                        // Its root is buried, tip just outside the cube. Use canonical
                        // coordinates so rebuilt and wrapped copies have the same silhouette.
                        if block.leaf()
                            && !distant
                            && neighbor.is_none()
                            && [u, -u, v, -v]
                                .into_iter()
                                .filter(|d| get(p + d.as_ivec3()).is_none())
                                .nth(1)
                                .is_some()
                        {
                            let Buffers {
                                positions,
                                normals,
                                colors,
                                uvs,
                                indices,
                            } = &mut *buffers;
                            let seed = hash((y as u32).wrapping_mul(31) ^ face as u32, x, z);
                            let (along, across) = if seed & 2 == 0 { (u, v) } else { (v, u) };
                            let axis = if seed & 1 == 0 { along } else { -along };
                            let n = normal.as_vec3();
                            let center = p.as_vec3() + Vec3::splat(0.5) + n * 0.43;
                            let spread = across * (0.45 + ((seed >> 1) & 7) as f32 * 0.019);
                            let tilt = axis * 0.43 + n * (0.30 + ((seed >> 4) & 7) as f32 * 0.012);
                            let start = positions.len() as u32;
                            for (i, d) in
                                [-tilt - spread, tilt - spread, tilt + spread, -tilt + spread]
                                    .into_iter()
                                    .enumerate()
                            {
                                positions.push((center + d).to_array());
                                normals.push(axis_normal(normal));
                                uvs.push(packed_uv(
                                    match block {
                                        Block::BirchLeaves => Tile::BirchSprigs,
                                        Block::SpruceLeaves => Tile::SpruceSprigs,
                                        _ => Tile::Sprigs,
                                    }
                                    .uv(i),
                                ));
                                colors.push([255; 4]);
                            }
                            indices.extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| start + i));
                        }
                        emit_face(buffers, p, face, block);
                    }
                }
            }
        }
        for patch in patches.list.drain(..) {
            patches.lookup[patch.key] = 0;
            let Buffers {
                positions,
                normals,
                colors,
                uvs,
                indices,
            } = if split && patch.origin.y < DEEP {
                &mut underground
            } else {
                &mut surface
            };
            let normal = axis_normal(FACES[patch.face].0);
            patch.rectangles(|p, u, v, tile, h, w| {
                let start = positions.len() as u32;
                positions.extend([p, p + u, p + u + v, p + v].map(|q| q.to_array()));
                normals.extend([normal; 4]);
                colors.extend([p, p + u, p + u + v, p + v].map(|q| pigment(tile, q, 255)));
                uvs.extend(tile.packed_patch(h, w));
                indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
            });
        }
        // Avoid retaining a huge list on every worker after a dense build.
        if patches.list.capacity() > 4096 {
            patches.list = Vec::new();
        }
        let deep = (!underground.positions.is_empty()).then(|| underground.finish());
        let field = (!plants.positions.is_empty()).then(|| plants.finish());
        // Find continuous volumes of rock in the same snapshot as the mesh.
        // The visibility test may only rely on cells that are definitely
        // opaque. A cave or an edit cuts off the volume above it.
        let mut slabs = Vec::new();
        if split && !distant && self.seed.is_some() {
            const SPAN: i32 = CHUNK / 2;
            for x in [0, SPAN] {
                'slab: for z in [0, SPAN] {
                    let corner = start_col + IVec2::new(x, z);
                    if corner.min_element() < -self.settings.radius
                        || corner.max_element() + SPAN > self.settings.radius
                    {
                        continue;
                    }
                    let mut bottom = MIN_Y;
                    let mut top = MAX_Y + 1;
                    for dz in 0..SPAN {
                        for dx in 0..SPAN {
                            let q = corner + IVec2::new(dx, dz);
                            let Some((c, edits)) = &columns[index(q)] else {
                                continue 'slab;
                            };
                            let Some(h) = c.height else { continue 'slab };
                            top = top.min(h + 1);
                            if let Some((i, word)) =
                                c.caves.air.iter().enumerate().rfind(|(_, w)| **w != 0)
                            {
                                bottom = bottom
                                    .max(MIN_Y + 64 * (i as i32 + 1) - word.leading_zeros() as i32);
                            }
                            if let Some((&y, _)) = edits.and_then(|m| m.range(..=h).next_back()) {
                                bottom = bottom.max(y + 1);
                            }
                            if top <= bottom {
                                continue 'slab;
                            }
                        }
                    }
                    let low = IVec3::new(corner.x, bottom, corner.y);
                    let high = IVec3::new(corner.x + SPAN, top, corner.y + SPAN);
                    slabs.push(bevy::camera::primitives::Aabb::from_min_max(
                        low.as_vec3(),
                        high.as_vec3(),
                    ));
                }
            }
        }
        TerrainLayers {
            surface: surface.finish(),
            deep,
            field,
            slabs: slabs.into_boxed_slice(),
        }
    }
}

pub(super) fn compact_indices(indices: Vec<u32>, vertices: usize) -> Indices {
    if vertices <= u16::MAX as usize + 1 {
        Indices::U16(indices.into_iter().map(|i| i as u16).collect())
    } else {
        Indices::U32(indices)
    }
}

// Each axial neighbor contributes to two corners. Sample it only once.
fn face_light(is_opaque: impl Fn(IVec3) -> bool, center: IVec3, u: IVec3, v: IVec3) -> [u8; 4] {
    let opaque = |offset| is_opaque(center + offset);
    let [l, r, d, t] = [-u, u, -v, v].map(opaque);
    let shade = |a: bool, b: bool, offset: IVec3| {
        if a && b {
            143
        } else {
            [255, 217, 179][usize::from(a || b) + usize::from(opaque(offset))]
        }
    };
    [
        shade(l, d, -u - v),
        shade(r, d, u - v),
        shade(r, t, u + v),
        shade(l, t, v - u),
    ]
}
#[test]
fn shared_samples_match_individual_corners() {
    let u = IVec3::X;
    let v = IVec3::Z;
    for mask in 0..256 {
        let get = |q| {
            [-u, u, -v, v, -u - v, u - v, u + v, v - u]
                .iter()
                .position(|&x| x == q)
                .filter(|i| mask & (1 << i) != 0)
                .map(|_| Block::Stone)
        };
        let expected = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
            .map(|(a, b)| corner_light(get, IVec3::ZERO, IVec3::ZERO, u * a, v * b));
        assert_eq!(
            face_light(|p| get(p).is_some(), IVec3::ZERO, u, v),
            expected.map(|v| (v * 255.).round() as u8)
        );
    }
}
#[test]
fn occlusion_matches_column_and_edit_precedence() {
    let edits = std::collections::BTreeMap::from([
        (MIN_Y + 1, None),
        (-64, Some(Block::Leaves)),
        (1, None),
        (63, Some(Block::Bricks)),
        (64, Some(Block::Tuft)),
        (MAX_Y, Some(Block::Stone)),
    ]);
    for height in [None, Some(-65), Some(0), Some(63), Some(MAX_Y)] {
        let c = Column {
            height,
            features: vec![
                (0, Block::Leaves),
                (1, Block::Wood),
                (2, Block::Wood),
                (2, Block::Leaves),
                (3, Block::Leaves),
                (3, Block::Wood),
            ],
            ..default()
        };
        for changes in [None, Some(&edits)] {
            let mask = Occlusion::new(&c, changes);
            for y in MIN_Y - 1..=MAX_Y + 1 {
                let block = changes
                    .and_then(|m| m.get(&y))
                    .copied()
                    .unwrap_or_else(|| c.block(y));
                assert_eq!(
                    mask.contains(y),
                    (MIN_Y..=MAX_Y).contains(&y) && block.is_some_and(|b| b.solid() && !b.leaf()),
                    "height={height:?} y={y}"
                );
            }
        }
    }
}
#[cfg(test)]
pub(super) fn corner_light(
    get: impl Fn(IVec3) -> Option<Block>,
    p: IVec3,
    normal: IVec3,
    u: IVec3,
    v: IVec3,
) -> f32 {
    let opaque = |d| get(p + normal + d).is_some_and(|b| b.solid() && !b.leaf());
    let a = opaque(u);
    let b = opaque(v);
    let occlusion = if a && b {
        3
    } else {
        usize::from(a) + usize::from(b) + usize::from(opaque(u + v))
    };
    [1., 0.85, 0.70, 0.56][occlusion]
}
