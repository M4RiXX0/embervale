use super::super::{Settings, World};
use super::*;
use crate::textures::Tile;
use Block::*;
use Facing::*;

#[test]
fn all_facings_preserve_the_front_lock_and_top_and_rear_seams() {
    for f in [South, North, West, East] {
        let front = f.front();
        let right = f.right();
        let center = Vec3::splat(0.5);
        for n in [front, right, -front, -right, IVec3::Y, IVec3::NEG_Y] {
            let expected = if n.y != 0 {
                Tile::ChestTop
            } else if n == front {
                Tile::ChestFront
            } else {
                Tile::ChestSide
            };
            assert_eq!(f.chest_uv(Chest, false, n, center).0, expected);
            if n == right || n == -right {
                assert_eq!(f.chest_uv(LargeChest, false, n, center).0, Tile::ChestSide);
            } else {
                let left = f.chest_uv(LargeChest, false, n, center + 0.5 * right.as_vec3());
                let other = f.chest_uv(LargeChest, true, n, center - 0.5 * right.as_vec3());
                assert_eq!(left, other);
                assert_eq!(left.1, [0.5, 0.5]);
                assert_eq!(
                    left.0,
                    if n.y != 0 {
                        Tile::LargeChestTop
                    } else if n == front {
                        Tile::LargeChestFront
                    } else {
                        Tile::LargeChestBack
                    }
                );
                let x = f.chest_uv(LargeChest, false, n, center).1[0];
                assert_eq!(x, if n == -front { 0.75 } else { 0.25 });
            }
        }
        let mut w = World {
            settings: Settings {
                radius: 16,
                wrap: true,
            },
            ..default()
        };
        let p = IVec3::new(0, 20, 0) + right * 15;
        let q = w.settings.canonical(p + right).unwrap();
        w.place_fixture(p, LargeChest, Fixture::new(f, false), |_, _| false)
            .unwrap();
        assert_eq!(w.fixture_root(q, LargeChest), Some(p));
        assert!(w.valid_fixtures());
        for at in [p, q] {
            let chunk = crate::world::chunk_of(at);
            let copy = w.mesh_snapshot(chunk);
            assert_eq!(copy.fixture_root(at, LargeChest), Some(p));
            assert_eq!(copy.fixtures.get(&p), w.fixtures.get(&p));
            assert!(copy.mesh(chunk).count_vertices() >= 20);
        }
        w.set(q, None);
        assert!(w.block(p).is_none() && w.block(q).is_none() && w.fixtures.is_empty());
    }
}

#[test]
fn two_blocks_are_reserved_atomically_and_a_chest_can_extend_to_the_left() {
    let mut w = World::default();
    let p = IVec3::new(2, 20, 1);
    w.set(p, Some(Tuft));
    for d in [IVec3::X, IVec3::Y, IVec3::NEG_X] {
        w.set(p + d, Some(Stone));
    }
    for b in [LargeChest, OakDoor] {
        assert!(w.place_fixture(p, b, default(), |_, _| false).is_none());
        assert_eq!(w.block(p), Some(Tuft));
        assert!(w.fixtures.is_empty());
    }
    w.set(p - IVec3::X, None);
    assert!(
        w.place_fixture(p, LargeChest, default(), |at, _| at == p - IVec3::X)
            .is_none()
    );
    assert_eq!(
        w.place_fixture(p, LargeChest, default(), |_, _| false),
        Some([Some(p - IVec3::X), Some(p)])
    );
    assert_eq!(w.fixture_root(p, LargeChest), Some(p - IVec3::X));
    w.set(p, None);
    assert_eq!(w.block(p + IVec3::X), Some(Stone));
    assert!(w.valid_fixtures());
}

#[test]
fn double_doors_turn_together_on_opposite_hinges_and_detach_cleanly() {
    let mut w = World {
        replica_changes: Some(default()),
        ..default()
    };
    let p = IVec3::new(15, 9, 3);
    let q = p + IVec3::X;
    let eye = Vec3::new(15.5, 10.6, 5.);
    for (cell, f) in [(q, North), (p, South)] {
        w.place_fixture(cell, BirchDoor, Fixture::new(f, false), |_, _| false)
            .unwrap();
    }
    assert!(w.valid_fixtures());
    assert_eq!(w.raycast(eye, Vec3::NEG_Z, 3.).unwrap().0, p + IVec3::Y);
    w.dirty.clear();
    w.replica_changes.as_mut().unwrap().clear();
    w.fixture_changes.clear();
    assert!(!w.toggle_fixture(p, |bounds| bounds.min.x > 16.));
    assert!(w.fixtures.values().all(|f| !f.open));
    assert!(w.toggle_fixture(q + IVec3::Y, |_| false));
    assert_eq!(w.fixture_changes.len(), 2);
    assert!(w.dirty.is_empty() && w.replica_changes.as_ref().unwrap().is_empty());
    assert!(w.fixtures.values().all(|f| f.open));
    assert!(w.raycast(eye, Vec3::NEG_Z, 3.).is_none());
    assert!(w.panel_bounds(p, BirchDoor).max.x < 15.2);
    assert!(w.panel_bounds(q, BirchDoor).min.x > 16.8);
    assert!(!w.toggle_fixture(q, |bounds| bounds.touches_player(
        Settings::default(),
        Vec3::new(15.5, 10.6, 3.06),
        0.
    )));
    assert!(w.toggle_fixture(p, |_| false));
    assert!(w.valid_fixtures());
    w.set(q + IVec3::Y, None);
    assert!(w.block(q).is_none() && w.block(q + IVec3::Y).is_none());
    assert_eq!(w.fixtures.len(), 1);
    assert!(!w.fixtures[&p].paired);
    assert!(w.toggle_fixture(p, |_| false));
    assert!(w.valid_fixtures());
}

#[test]
fn four_pixel_windows_and_doors_match_animation_endpoints_and_collision() {
    for f in [North, South, East, West] {
        for (block, flat) in [
            (StickWindow, false),
            (StickWindow, true),
            (SpruceDoor, false),
        ] {
            let p = IVec3::new(4, 8, -2);
            let mut w = World::default();
            w.place_fixture(p, block, Fixture::new(f, flat), |_, _| false)
                .unwrap();
            let closed = w.panel_bounds(p, block);
            if block == StickWindow {
                assert_eq!((closed.min + closed.max) * 0.5, p.as_vec3() + 0.5);
            }
            for open in [false, true] {
                let bounds = w.panel_bounds(p, block);
                let mut size = bounds.max - bounds.min;
                assert_eq!(size.min_element(), 4. / 32.);
                assert!(bounds.min.cmpge(p.as_vec3()).all());
                assert!(bounds.max.cmple(p.as_vec3() + 1.).all());
                let tf = w.fixtures[&p].panel(block, f32::from(open));
                let local = Vec3::new(1., if block.door() { 2. } else { 1. }, THICKNESS);
                let extent = (tf.rotation * local).abs();
                if block.door() {
                    size.y = 2.;
                }
                assert!((extent - size).abs().max_element() < 0.00001);
                assert!(
                    tf.translation
                        .distance(bounds.min - p.as_vec3() + size * 0.5)
                        < 0.00001
                );
                assert!(w.toggle_fixture(p, |_| false));
            }
            assert!(w.valid_fixtures());
        }
    }
}
