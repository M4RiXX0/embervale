//! Sea and lake water. A separate transparent surface lets the bed remain
//! visible, and keeps water out of the solid voxel and shadow passes.
use super::{CHUNK, Generator, SEA, World};
use bevy::{
    mesh::{Indices, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, PrimitiveTopology, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Surface {
    #[uniform(107)]
    pub orbit: Vec2,
    #[uniform(0)]
    pub wake: Vec4,
    #[uniform(102)]
    pub cloud_settings: Vec4,
    #[texture(103, dimension = "3d")]
    #[sampler(104)]
    pub volume: Handle<Image>,
    #[uniform(105)]
    pub sky_style: Vec4,
}
impl Material for Surface {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/water.wgsl".into()
    }
    // One surface, including when diving. The fragment shader derives the
    // normal from the waves, so the mesh only stores positions and tint.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// Only change the shared water material when a swimmer disturbs the surface.
pub fn update_wake(
    materials: Res<crate::TerrainMaterial>,
    mut water: ResMut<Assets<Surface>>,
    player: Single<(&crate::player::Player, &Transform)>,
    session: Res<crate::game::Session>,
) {
    let (state, camera) = *player;
    let wake = if session.menu {
        Vec4::ZERO
    } else {
        state.wake(camera.translation)
    };
    if water.get(&materials.2).is_some_and(|s| s.wake != wake) {
        water.get_mut(&materials.2).unwrap().wake = wake;
    }
}

impl World {
    /// Depth of a natural water column. Placing a block displaces water;
    /// removing it opens the cell again. Excavations on dry land stay dry.
    fn water_bed(&self, pos: IVec2) -> Option<(IVec2, i32)> {
        if self.generator == Generator::Legacy {
            return None;
        }
        let p = self
            .settings
            .canonical(IVec3::new(pos.x, SEA - 1, pos.y))?
            .xz();
        let mut bed = self.cached_ground(self.seed?, p).height?;
        if bed >= SEA - 1 {
            return None;
        }
        if let Some(edits) = self.edits.get(&p) {
            // Planting in an excavated cell replaces the excavation edit.
            // Only solid blocks can raise the bed again.
            if edits.contains_key(&bed) {
                while bed > super::MIN_Y && !self.solid(IVec3::new(p.x, bed, p.y)) {
                    bed -= 1;
                }
            }
        }
        Some((p, bed))
    }
    pub fn water_depth(&self, pos: IVec2) -> i32 {
        let Some((p, mut bed)) = self.water_bed(pos) else {
            return 0;
        };
        if let Some(edits) = self.edits.get(&p)
            && let Some((&y, _)) = edits
                .range(bed..SEA)
                .rev()
                .find(|(_, b)| b.is_some_and(|b| b.solid()))
        {
            bed = y;
        }
        SEA - 1 - bed
    }
    /// Intersect the actual water surface. A displaced cell or a covered
    /// pool cannot be used through a bridge, wall or cave ceiling.
    pub fn can_drink(&self, camera: &Transform) -> bool {
        let eye = camera.translation;
        let dir = *camera.forward();
        if eye.y < SEA as f32 {
            return self.submerged(eye);
        }
        if dir.y >= 0. {
            return false;
        }
        let distance = (SEA as f32 - eye.y - 0.01) / dir.y;
        let offset = dir * distance;
        distance <= 4.5 && self.submerged(eye + offset) && !self.obstructed(eye, offset)
    }

    pub fn submerged(&self, point: Vec3) -> bool {
        if point.y >= SEA as f32 {
            return false;
        }
        let cell = point.floor().as_ivec3();
        let Some((p, bed)) = self.water_bed(cell.xz()) else {
            return false;
        };
        // A bridge suppresses the top face, but the space underneath stays wet.
        cell.y > bed
            && !self
                .edits
                .get(&p)
                .and_then(|col| col.get(&cell.y))
                .copied()
                .flatten()
                .is_some_and(super::Block::solid)
    }

    pub fn water_mesh(&self, chunk: IVec2) -> Option<Mesh> {
        if self.generator == Generator::Legacy {
            return None;
        }
        let base = chunk * CHUNK;
        let mut depth = [[0; SIDE + 2]; SIDE + 2];
        let mut wet = [[false; SIDE]; SIDE];
        let mut present = false;
        for (z, row) in depth.iter_mut().enumerate() {
            for (x, d) in row.iter_mut().enumerate() {
                let p = base + IVec2::new(x as i32 - 1, z as i32 - 1);
                *d = self.water_depth(p);
                if *d > 0
                    && (1..=SIDE).contains(&x)
                    && (1..=SIDE).contains(&z)
                    && p.min_element() >= -self.settings.radius
                    && p.max_element() < self.settings.radius
                {
                    wet[z - 1][x - 1] = true;
                    present = true;
                }
            }
        }
        present.then(|| mesh_surface(base, wet, &depth))
    }
}

const SIDE: usize = CHUNK as usize;
type Depth = [[i32; SIDE + 2]; SIDE + 2];

fn tint(depth: &Depth, x: usize, z: usize) -> [u8; 4] {
    let cells = [
        depth[z][x],
        depth[z][x + 1],
        depth[z + 1][x],
        depth[z + 1][x + 1],
    ];
    // Encode the mean depth over the four neighbours up to 16 blocks.
    let sum = cells.iter().sum::<i32>().min(64);
    let edge = if cells.contains(&0) { 255 } else { 0 };
    [((sum * 255 + 32) / 64) as u8, edge, 0, 255]
}

// Only merge cells whose four corners and entire interior have identical
// shader inputs. Foam and depth gradients retain the original triangulation.
fn mesh_surface(base: IVec2, mut wet: [[bool; SIDE]; SIDE], depth: &Depth) -> Mesh {
    let tints: [[_; SIDE + 1]; SIDE + 1] =
        std::array::from_fn(|z| std::array::from_fn(|x| tint(depth, x, z)));
    let mut grid = [[None; SIDE + 1]; SIDE + 1];
    let mut points = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for z in 0..SIDE {
        for x in 0..SIDE {
            if !wet[z][x] {
                continue;
            }
            let color = tints[z][x];
            let flat = |a: usize, b: usize| {
                wet[b][a]
                    && tints[b][a] == color
                    && tints[b][a + 1] == color
                    && tints[b + 1][a] == color
                    && tints[b + 1][a + 1] == color
            };
            let (mut end_x, mut end_z) = (x + 1, z + 1);
            if flat(x, z) {
                while end_x < SIDE && flat(end_x, z) {
                    end_x += 1;
                }
                while end_z < SIDE && (x..end_x).all(|a| flat(a, end_z)) {
                    end_z += 1;
                }
            }
            for row in &mut wet[z..end_z] {
                row[x..end_x].fill(false);
            }
            let corners = [(x, z), (x, end_z), (end_x, end_z), (end_x, z)].map(|(a, b)| {
                *grid[b][a].get_or_insert_with(|| {
                    let index = points.len() as u16;
                    points.push([
                        (base.x + a as i32) as f32,
                        SEA as f32,
                        (base.y + b as i32) as f32,
                    ]);
                    colors.push(tints[b][a]);
                    index
                })
            });
            indices.extend([0, 1, 2, 0, 2, 3].map(|i| corners[i]));
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(
        bevy::mesh::MeshVertexAttribute {
            format: bevy::render::render_resource::VertexFormat::Unorm8x4,
            ..Mesh::ATTRIBUTE_COLOR
        },
        bevy::mesh::VertexAttributeValues::Unorm8x4(colors),
    )
    .with_inserted_indices(Indices::U16(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deep_water_uses_one_quad_without_duplicate_faces_or_normals() {
        let mesh = mesh_surface(
            IVec2::ZERO,
            [[true; SIDE]; SIDE],
            &[[12; SIDE + 2]; SIDE + 2],
        );
        assert_eq!(mesh.count_vertices(), 4);
        assert!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).is_none());
        assert_eq!(mesh.indices().unwrap().len(), 6);
        assert_eq!(mesh.get_vertex_buffer_size(), 64);
    }

    #[test]
    fn rectangles_preserve_all_shore_samples_and_holes() {
        let mut depth = [[12; SIDE + 2]; SIDE + 2];
        depth[4][3] = 0;
        depth[2][8] = 4;
        depth[8].fill(0);
        depth[6][9] = 1;
        depth[12][13] = 0;
        let wet = std::array::from_fn(|z| std::array::from_fn(|x| depth[z + 1][x + 1] > 0));
        let mesh = mesh_surface(IVec2::ZERO, wet, &depth);
        let points = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let bevy::mesh::VertexAttributeValues::Unorm8x4(colors) =
            mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap()
        else {
            panic!()
        };
        let mut covered = [[false; SIDE]; SIDE];
        let Indices::U16(indices) = mesh.indices().unwrap() else {
            panic!()
        };
        for face in indices.as_chunks::<6>().0 {
            let from = face[0] as usize;
            let to = face[2] as usize;
            let [x, _, z] = points[from].map(|v| v as usize);
            let [end_x, _, end_z] = points[to].map(|v| v as usize);
            for &i in face {
                let [a, _, b] = points[i as usize].map(|v| v as usize);
                assert_eq!(colors[i as usize], tint(&depth, a, b));
            }
            if end_x - x > 1 || end_z - z > 1 {
                for b in z..=end_z {
                    for a in x..=end_x {
                        assert_eq!(tint(&depth, a, b), colors[from]);
                    }
                }
            }
            for row in &mut covered[z..end_z] {
                for cell in &mut row[x..end_x] {
                    assert!(!*cell);
                    *cell = true;
                }
            }
        }
        assert_eq!(covered, wet);
    }
}
