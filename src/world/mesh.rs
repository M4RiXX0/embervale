//! Worker snapshot, visible faces, vertex lighting and index compression.
use super::*;
use bevy::{asset::RenderAssetUsages, mesh::Indices, render::render_resource::PrimitiveTopology};
const N: usize = crate::textures::REPEAT;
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
        if block.is_some_and(|b| b.placeable() && b != Block::Leaves) {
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
impl World {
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
            return copy;
        }
        for x in origin.x - 1..=origin.x + CHUNK {
            for z in origin.y - 1..=origin.y + CHUNK {
                if let Some(q) = self.settings.canonical(IVec3::new(x, 0, z))
                    && let Some(edits) = self.edits.get(&q.xz())
                {
                    copy.edits.insert(q.xz(), edits.clone());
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
        PATCHES.with_borrow_mut(|patches| self.mesh_into::<SIDE>(chunk, distant, patches))
    }
    fn mesh_into<const SIDE: i32>(
        &self,
        chunk: IVec2,
        distant: bool,
        patches: &mut Patches,
    ) -> Mesh {
        let mut positions = Vec::with_capacity((SIDE * SIDE * 12) as usize);
        let mut normals = Vec::with_capacity(positions.capacity());
        let mut colors = Vec::with_capacity(positions.capacity());
        let mut uvs = Vec::with_capacity(positions.capacity());
        let mut indices = Vec::with_capacity(positions.capacity() * 3 / 2);
        let faces = FACES;
        // A one-cell halo supplies face visibility and corner AO across seams.
        let start_col = chunk * SIDE;
        let stride = SIDE + 2;
        let mut columns: Vec<_> = (0..stride * stride)
            .map(|i| {
                let q = start_col + IVec2::new(i % stride, i / stride) - IVec2::ONE;
                let pos = self.settings.canonical(IVec3::new(q.x, 0, q.y))?.xz();
                Some((
                    self.seed
                        .map_or_else(Column::default, |seed| self.cached_ground(seed, pos)),
                    self.edits.get(&pos),
                ))
            })
            .collect();
        // Scatter each tree into the halo once, in the same root order as column().
        if let Some(seed) = self.seed {
            let base = start_col - IVec2::ONE;
            for x in -2..stride + 2 {
                for z in -2..stride + 2 {
                    let Some(h) = self.tree(seed, base + IVec2::new(x, z)) else {
                        continue;
                    };
                    for u in (x - 2).max(0)..=(x + 2).min(stride - 1) {
                        for v in (z - 2).max(0)..=(z + 2).min(stride - 1) {
                            if (u - x).abs() + (v - z).abs() <= 3
                                && let Some((c, _)) = &mut columns[(u + v * stride) as usize]
                            {
                                Self::grow(c, h, u - x, v - z);
                            }
                        }
                    }
                }
            }
            if !distant {
                for (i, col) in columns.iter_mut().enumerate() {
                    let Some((c, _)) = col else { continue };
                    let q = base + IVec2::new(i as i32 % stride, i as i32 / stride);
                    let pos = self.settings.canonical(IVec3::new(q.x, 0, q.y)).unwrap();
                    self.scatter(c, seed, pos.xz());
                }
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
        let masks: Vec<_> = columns
            .iter()
            .map(|column| {
                column
                    .as_ref()
                    .map_or_else(Occlusion::default, |(c, e)| Occlusion::new(c, *e))
            })
            .collect();
        let opaque = |p: IVec3| masks[index(p.xz())].contains(p.y);
        let mut candidates = Vec::new();
        // Partial edge chunks own only canonical cells, even in a wrapping world.
        let r = self.settings.radius;
        for x in start_col.x.max(-r)..(start_col.x + SIDE).min(r) {
            for z in start_col.y.max(-r)..(start_col.y + SIDE).min(r) {
                let q = IVec2::new(x, z);
                let (col, _) = columns[index(q)].as_ref().unwrap();
                candidates.clear();
                let mut low = col.height.unwrap_or(SEA);
                for d in [IVec2::ZERO, IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                    if let Some((other, edits)) = &columns[index(q + d)] {
                        if let Some(h) = other.height {
                            low = low.min(h + 1);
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
                if let Some(h) = col.height {
                    candidates.extend(low..=h);
                }
                candidates.extend(col.features.iter().map(|t| t.0));
                candidates.sort_unstable();
                candidates.dedup();
                for &y in &candidates {
                    let p = IVec3::new(x, y, z);
                    let Some(block) = get(p) else { continue };
                    if !block.placeable() {
                        // Crossed cutouts share the chunk mesh, with a low, flat twig on the ground.
                        let center = p.as_vec3() + Vec3::new(0.5, 0., 0.5);
                        let size = if self.seed.is_none() {
                            Vec3::ONE
                        } else {
                            block.bounds()
                        };
                        if block == Block::Pebble && self.seed.is_some() {
                            // Square stone, inset from the voxel edges. Its base sits on the turf.
                            for &(normal, corner, u, v) in &faces {
                                if normal == IVec3::NEG_Y {
                                    continue;
                                }
                                let start = positions.len() as u32;
                                for d in [corner, corner + u, corner + u + v, corner + v] {
                                    let local = Vec3::new(d.x - 0.5, d.y, d.z - 0.5);
                                    positions.push((center + size * local).to_array());
                                    normals.push(normal.as_vec3().to_array());
                                    // Project onto the two face axes at native texel density.
                                    let point = size * local;
                                    uvs.push(Tile::Stone.project(point.dot(v), point.dot(u)));
                                    colors.push([255; 4]);
                                }
                                indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
                            }
                            continue;
                        }
                        let flat = block == Block::Stick && self.seed.is_some();
                        for sign in [-1., 1.] {
                            let (up, across, origin) = if flat {
                                if sign < 0. {
                                    continue;
                                }
                                (
                                    Vec3::NEG_Z * (22. / 32.),
                                    Vec3::X * (30. / 32.),
                                    center + Vec3::Y * 0.025,
                                )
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
                                normals.push(Vec3::Y.to_array());
                                uvs.push(block.tile(IVec3::Y).uv(i));
                                colors.push([255; 4]);
                            }
                            indices.extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| start + i));
                        }
                        continue;
                    }
                    for (face, &(normal, corner, u, v)) in faces.iter().enumerate() {
                        if (y == MIN_Y && normal == IVec3::NEG_Y)
                            || (!self.settings.wrap && columns[index(q + normal.xz())].is_none())
                        {
                            continue;
                        }
                        let neighbor = get(p + normal);
                        if neighbor.is_some_and(|b| {
                            b.placeable() && (b != Block::Leaves || block == Block::Leaves)
                        }) {
                            continue;
                        }
                        // A slanted cutout breaks the outer silhouette of near leaves.
                        // Its root is buried, tip just outside the cube. Use canonical
                        // coordinates so rebuilt and wrapped copies have the same silhouette.
                        if block == Block::Leaves
                            && !distant
                            && neighbor.is_none()
                            && [u, -u, v, -v]
                                .into_iter()
                                .filter(|d| get(p + d.as_ivec3()).is_none())
                                .nth(1)
                                .is_some()
                        {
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
                                normals.push(n.to_array());
                                uvs.push(Tile::Sprigs.uv(i));
                                colors.push([255; 4]);
                            }
                            indices.extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| start + i));
                        }
                        let brightness = face_light(opaque, p + normal, u.as_ivec3(), v.as_ivec3());
                        let tile = block.tile(normal);
                        if brightness == [1.; 4] {
                            patches.add::<SIDE>(face, p, tile);
                            continue;
                        }
                        let start = positions.len() as u32;
                        for (index, local) in [corner, corner + u, corner + u + v, corner + v]
                            .into_iter()
                            .enumerate()
                        {
                            positions.push((p.as_vec3() + local).to_array());
                            normals.push(normal.as_vec3().to_array());
                            let shade = (brightness[index] * 255.).round() as u8;
                            colors.push([shade, shade, shade, 255]);
                            uvs.push(tile.uv(index));
                        }
                        // Choose the diagonal that reduces interpolation artifacts in voxel AO.
                        let face_indices =
                            if brightness[0] + brightness[2] > brightness[1] + brightness[3] {
                                [0, 1, 3, 1, 2, 3]
                            } else {
                                [0, 1, 2, 0, 2, 3]
                            };
                        indices.extend(face_indices.map(|index| start + index));
                    }
                }
            }
        }
        for patch in patches.list.drain(..) {
            patches.lookup[patch.key] = 0;
            let normal = FACES[patch.face].0.as_vec3().to_array();
            patch.rectangles(|p, u, v, tile, h, w| {
                let start = positions.len() as u32;
                positions.extend([p, p + u, p + u + v, p + v].map(|q| q.to_array()));
                normals.extend([normal; 4]);
                colors.extend([[255; 4]; 4]);
                uvs.extend([0, 1, 2, 3].map(|i| tile.repeated(i, h, w)));
                indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
            });
        }
        // Avoid retaining a huge list on every worker after a dense build.
        if patches.list.capacity() > 4096 {
            patches.list = Vec::new();
        }
        let indices = compact_indices(indices, positions.len());
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(
            bevy::mesh::MeshVertexAttribute {
                format: bevy::render::render_resource::VertexFormat::Unorm8x4,
                ..Mesh::ATTRIBUTE_COLOR
            },
            bevy::mesh::VertexAttributeValues::Unorm8x4(colors),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(indices)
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
fn face_light(is_opaque: impl Fn(IVec3) -> bool, center: IVec3, u: IVec3, v: IVec3) -> [f32; 4] {
    let opaque = |offset| is_opaque(center + offset);
    let [l, r, d, t] = [-u, u, -v, v].map(opaque);
    let shade = |a: bool, b: bool, offset: IVec3| {
        if a && b {
            0.56
        } else {
            [1., 0.85, 0.70][usize::from(a || b) + usize::from(opaque(offset))]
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
            expected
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
                    (MIN_Y..=MAX_Y).contains(&y)
                        && block.is_some_and(|b| b.placeable() && b != Block::Leaves),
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
    let opaque = |d| get(p + normal + d).is_some_and(|b| b.placeable() && b != Block::Leaves);
    let a = opaque(u);
    let b = opaque(v);
    let occlusion = if a && b {
        3
    } else {
        usize::from(a) + usize::from(b) + usize::from(opaque(u + v))
    };
    [1., 0.85, 0.70, 0.56][occlusion]
}
