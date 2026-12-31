//! Sea and lake water. A separate transparent surface lets the bed remain
//! visible, and keeps water out of the solid voxel and shadow passes.
use super::{CHUNK, Generator, SEA, World};
use bevy::{
    mesh::Indices,
    prelude::*,
    render::render_resource::{AsBindGroup, PrimitiveTopology},
};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Surface {
    #[uniform(0)]
    pub wake: Vec4,
}
impl Material for Surface {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shaders/water.wgsl".into()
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
        const SIDE: usize = CHUNK as usize + 2;
        let mut depth = [[0; SIDE]; SIDE];
        for (z, row) in depth.iter_mut().enumerate() {
            for (x, d) in row.iter_mut().enumerate() {
                *d = self.water_depth(base + IVec2::new(x as i32 - 1, z as i32 - 1));
            }
        }
        // Each grid intersection is shared by up to four water cells.
        let mut grid = [[None; SIDE - 1]; SIDE - 1];
        let mut points = Vec::new();
        let mut colors = Vec::new();
        let mut indices = Vec::new();
        for z in 0..CHUNK as usize {
            for x in 0..CHUNK as usize {
                let p = base + IVec2::new(x as i32, z as i32);
                if depth[z + 1][x + 1] == 0
                    || p.min_element() < -self.settings.radius
                    || p.max_element() >= self.settings.radius
                {
                    continue;
                }
                let corners = [(0, 0), (0, 1), (1, 1), (1, 0)].map(|(u, v)| {
                    let a = x + u;
                    let b = z + v;
                    *grid[b][a].get_or_insert_with(|| {
                        let index = points.len() as u16;
                        let cells = [
                            depth[b][a],
                            depth[b][a + 1],
                            depth[b + 1][a],
                            depth[b + 1][a + 1],
                        ];
                        let d = cells.iter().sum::<i32>() as f32 * 0.25;
                        let edge = if cells.contains(&0) { 255 } else { 0 };
                        points.push([(p.x + u as i32) as f32, SEA as f32, (p.y + v as i32) as f32]);
                        colors.push([((d / 8.) * 255.).round() as u8, edge, 0, 255]);
                        index
                    })
                });
                // Visible from the shore and when looking up while diving.
                indices.extend([0, 1, 2, 0, 2, 3, 2, 1, 0, 3, 2, 0].map(|i| corners[i]));
            }
        }
        if points.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                bevy::asset::RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; points.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
            .with_inserted_attribute(
                bevy::mesh::MeshVertexAttribute {
                    format: bevy::render::render_resource::VertexFormat::Unorm8x4,
                    ..Mesh::ATTRIBUTE_COLOR
                },
                bevy::mesh::VertexAttributeValues::Unorm8x4(colors),
            )
            .with_inserted_indices(Indices::U16(indices)),
        )
    }
}
