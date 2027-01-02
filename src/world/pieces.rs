//! Model parts on the block pixel grid, shared by terrain, props and icons.
use super::{Block, Hitbox, Tile};
use bevy::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct Part {
    pub bounds: Hitbox,
    pub tile: Tile,
    pub tint: [u8; 3],
    pub end: Option<usize>,
}
impl Part {
    pub(super) const fn grid<const SIDE: u8>(
        min: [u8; 3],
        max: [u8; 3],
        tile: Tile,
        tint: [u8; 3],
        end: Option<usize>,
    ) -> Self {
        const fn point<const SIDE: u8>(p: [u8; 3]) -> Vec3 {
            Vec3::new(
                p[0] as f32 / SIDE as f32,
                p[1] as f32 / SIDE as f32,
                p[2] as f32 / SIDE as f32,
            )
        }
        Self {
            bounds: Hitbox {
                min: point::<SIDE>(min),
                max: point::<SIDE>(max),
            },
            tile,
            tint,
            end,
        }
    }

    pub fn face(&self, axis: usize) -> Tile {
        if self.end == Some(axis) {
            Tile::LogTop
        } else {
            self.tile
        }
    }
}

/// In the shared model space, the panel runs along X, with its front on +Z.
/// Build the mirrored model explicitly to keep backface culling intact.
pub fn panel(block: Block, right: bool, mut emit: impl FnMut(Part)) {
    let mut add = |mut min: [u8; 3], mut max: [u8; 3], tile, tint| {
        if right {
            (min[0], max[0]) = (32 - max[0], 32 - min[0]);
        }
        emit(Part::grid::<32>(min, max, tile, tint, None));
    };
    if block == Block::StickWindow {
        let bark = Tile::LogSide;
        // Six sticks. The two middle rails form an open cross.
        for x in [0, 14, 28] {
            add([x, 0, 14], [x + 4, 32, 18], bark, [255, 242, 212]);
        }
        for y in [0, 14, 28] {
            for x in [4, 18] {
                add([x, y, 14], [x + 10, y + 4, 18], bark, [236, 202, 160]);
            }
        }
        return;
    }
    debug_assert!(block.door());
    let board = block.tile(IVec3::Z);
    let frame = [190, 173, 158];
    let edge = [218, 199, 172];
    let iron = [99, 99, 115];
    let brass = [255, 198, 85];
    // Outer stiles, raised rails and a recessed lower panel.
    for x in [0, 27] {
        add([x, 0, 14], [x + 5, 64, 18], board, frame);
    }
    for (lo, hi) in [(0, 5), (29, 36), (59, 64)] {
        add([5, lo, 14], [27, hi, 18], board, edge);
    }
    add([5, 5, 15], [27, 29, 17], board, [255; 3]);
    for x in [11, 19] {
        add([x, 5, 14], [x + 2, 29, 18], board, edge);
    }
    // A view through the upper lights. Species have different muntins.
    let bars: &[u8] = match block {
        Block::SpruceDoor => &[10, 20],
        Block::BirchDoor => &[],
        _ => &[15],
    };
    for &x in bars {
        add([x, 36, 15], [x + 2, 59, 17], board, edge);
    }
    for y in if block == Block::BirchDoor {
        &[42, 51][..]
    } else {
        &[47][..]
    } {
        add([5, *y, 14], [27, *y + 2, 18], board, frame);
    }
    for (z, knob) in [(13, 12), (18, 19)] {
        for y in [8, 50] {
            add([0, y, z], [5, y + 4, z + 1], Tile::Slate, iron);
        }
        add([23, 29, z], [27, 36, z + 1], Tile::Slate, iron);
        add([24, 32, knob], [28, 35, knob + 1], Tile::Limestone, brass);
    }
}

/// The visible steps and selection rays share these local boxes. They are
/// pickable without becoming obstacles for players or wildlife.
pub(super) fn forage(block: Block) -> Option<&'static [Part]> {
    use Tile::{Limestone, RockChip};
    const fn chip(lo: [u8; 3], hi: [u8; 3], tint: [u8; 3]) -> Part {
        Part::grid::<64>(lo, hi, RockChip, tint, None)
    }
    const PEBBLE: [Part; 4] = [
        chip([19, 0, 23], [45, 7, 41], [201, 199, 190]),
        chip([23, 0, 19], [40, 5, 23], [168, 166, 155]),
        chip([24, 0, 41], [42, 4, 45], [192, 187, 172]),
        chip([22, 7, 25], [40, 12, 39], [255, 249, 228]),
    ];
    // Dark core, fracture plane and a narrow pale striking edge.
    const FLINT: [Part; 4] = [
        chip([21, 0, 30], [37, 6, 41], [27, 38, 69]),
        chip([28, 0, 26], [41, 5, 30], [49, 81, 132]),
        chip([34, 0, 23], [43, 3, 26], [159, 204, 217]),
        chip([25, 6, 30], [34, 10, 37], [92, 139, 203]),
    ];
    const MUSHROOM: [Part; 6] = [
        Part::grid::<64>([22, 0, 24], [29, 14, 32], Limestone, [246, 202, 139], None),
        Part::grid::<64>([17, 14, 18], [36, 21, 36], Limestone, [126, 29, 9], None),
        Part::grid::<64>([20, 21, 21], [33, 27, 34], Limestone, [207, 62, 13], None),
        Part::grid::<64>([36, 0, 36], [42, 8, 42], Limestone, [240, 180, 118], None),
        Part::grid::<64>([32, 8, 32], [47, 13, 46], Limestone, [135, 29, 7], None),
        Part::grid::<64>([35, 13, 35], [44, 17, 43], Limestone, [196, 51, 9], None),
    ];
    match block {
        Block::Pebble => Some(&PEBBLE),
        Block::Flint => Some(&FLINT),
        Block::Mushroom => Some(&MUSHROOM),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loose_items_leave_exposed_corners_targetable() {
        let p = IVec3::Y;
        let mut world = super::super::World::default();
        world.set(IVec3::ZERO, Some(Block::Dirt));
        for b in [Block::Pebble, Block::Flint, Block::Mushroom] {
            world.set(p, Some(b));
            let hit = |x: f32, z: f32| {
                world
                    .raycast(Vec3::new(x, 2., z), Vec3::NEG_Y, 2.)
                    .unwrap()
                    .0
            };
            let parts = forage(b).unwrap();
            for part in parts {
                let bounds = part.bounds;
                assert!(bounds.min.cmpge(Vec3::ZERO).all() && bounds.max.cmple(Vec3::ONE).all());
                assert!(bounds.min.cmplt(bounds.max).all());
                let center = 0.5 * (bounds.min + bounds.max);
                assert_eq!(hit(center.x, center.z), p);
                assert!(world.solid_at(p.as_vec3() + center).is_none());
            }
            assert_eq!(hit(0.5, 0.5), p);
            let corner = if b == Block::Mushroom {
                (0.68, 0.34)
            } else if b == Block::Pebble {
                (0.32, 0.32)
            } else {
                (0.34, 0.365)
            };
            assert_eq!(hit(corner.0, corner.1), IVec3::ZERO, "{b:?}");
        }
    }
}
