//! Cold fire pits are part of the ordinary terrain mesh, including when
//! dropped or held. Their inventory icons use the same cuts of stone and wood.
use super::{Block, Hitbox, Tile};
use bevy::prelude::*;

pub(crate) struct Part {
    pub bounds: Hitbox,
    pub tile: Tile,
    pub tint: [u8; 3],
    end: Option<usize>,
}
impl Part {
    pub fn face(&self, axis: usize) -> Tile {
        if self.end == Some(axis) {
            Tile::LogTop
        } else {
            self.tile
        }
    }
}

pub fn height(fire: Block) -> f32 {
    if fire == Block::Campfire {
        12. / 32.
    } else {
        26. / 32.
    }
}

pub fn pieces(fire: Block, mut emit: impl FnMut(Part)) {
    use Tile::*;
    let mut add = |min: [u8; 3], max: [u8; 3], tile, tint, end| {
        let local = |p: [u8; 3]| Vec3::from_array(p.map(|n| n as f32 / 32.));
        emit(Part {
            bounds: Hitbox {
                min: local(min),
                max: local(max),
            },
            tile,
            tint,
            end,
        });
    };
    let white = [255; 3];
    let iron = [110, 110, 125];
    let copper = [245, 160, 88];
    if fire == Block::Campfire {
        // Irregular ring with gaps at the corners and four crossed split logs.
        for (i, (x, z)) in [
            (3, 1),
            (10, 0),
            (17, 1),
            (24, 2),
            (26, 9),
            (25, 16),
            (25, 23),
            (18, 26),
            (11, 25),
            (4, 26),
            (1, 19),
            (0, 12),
            (1, 6),
        ]
        .into_iter()
        .enumerate()
        {
            let w = if x < 25 { 6 } else { 5 };
            let t = if i % 3 == 0 { [230, 210, 198] } else { white };
            add(
                [x, 0, z],
                [x + w, 4 + (i % 3) as u8, z + 5],
                if i % 4 == 0 { Slate } else { Stone },
                t,
                None,
            );
        }
        add([7, 0, 7], [25, 2, 25], Basalt, [94, 65, 58], None);
        for x in [9, 18] {
            add([x, 2, 5], [x + 5, 7, 26], LogSide, white, Some(2));
        }
        for z in [10, 17] {
            add(
                [4, 7, z],
                [28, 12, z + 5],
                LogSide,
                [215, 173, 140],
                Some(0),
            );
        }
    } else {
        // Raised brick brazier. Recessed charcoal bed, stone feet, copper
        // bands and forged corner straps. All surfaces stay on the voxel grid.
        add([1, 0, 1], [31, 4, 31], Slate, white, None);
        add([3, 4, 3], [29, 18, 29], Bricks, [233, 203, 181], None);
        add([2, 5, 2], [30, 7, 30], Limestone, copper, None);
        add([2, 15, 2], [30, 17, 30], Limestone, copper, None);
        add([0, 18, 0], [32, 21, 32], Basalt, white, None);
        add([3, 21, 3], [29, 22, 29], HearthTop, [147, 111, 100], None);
        for x in [1, 26] {
            add([x, 21, 1], [x + 5, 26, 31], Slate, white, None);
            for z in [1, 26] {
                add([x, 4, z], [x + 5, 18, z + 5], Stone, iron, None);
                add(
                    [x + 1, 9, z - 1],
                    [x + 4, 12, z + 6],
                    Limestone,
                    copper,
                    None,
                );
                add(
                    [x - 1, 9, z + 1],
                    [x + 6, 12, z + 4],
                    Limestone,
                    copper,
                    None,
                );
            }
        }
        for z in [1, 26] {
            add([6, 21, z], [26, 25, z + 5], Slate, white, None);
        }
        for x in [8, 13, 18, 23] {
            add([x, 22, 6], [x + 2, 24, 26], Basalt, iron, None);
        }
    }
}

#[test]
fn the_model_and_the_selection_box_share_their_height() {
    for block in [Block::Hearth, Block::Campfire] {
        let mut top = 0_f32;
        pieces(block, |p| {
            assert!(p.bounds.min.cmpge(Vec3::ZERO).all());
            assert!(p.bounds.max.cmple(Vec3::ONE).all());
            assert!(p.bounds.min.cmplt(p.bounds.max).all());
            top = top.max(p.bounds.max.y);
        });
        assert_eq!(top, height(block));
        let mut world = super::World::default();
        world.set(IVec3::ZERO, Some(block));
        let eye = Vec3::new(0.5, top + 0.01, 2.);
        assert!(world.target(eye, Vec3::NEG_Z, 4.).is_none());
        assert_eq!(
            world
                .target(eye - Vec3::Y * 0.02, Vec3::NEG_Z, 4.)
                .unwrap()
                .2,
            block
        );
        assert!(
            world
                .solid_at(eye - Vec3::Y * 0.02 - Vec3::Z * 1.5)
                .is_some()
        );
        assert!(world.solid_at(eye - Vec3::Z * 1.5).is_none());
    }
}
