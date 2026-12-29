use super::mesh::{compact_indices, corner_light};
use super::*;
use bevy::mesh::Indices;
#[test]
fn sparse_snapshot_includes_exactly_the_one_cell_halo() {
    let mut w = World::default();
    for x in [-18, -17, -16, -1, 0, 1] {
        w.set(IVec3::new(x, 512, 0), Some(Block::Stone));
    }
    let copy = w.mesh_snapshot(IVec2::NEG_X);
    assert_eq!(copy.edits.len(), 4);
    for x in [-17, -16, -1, 0] {
        assert!(copy.solid(IVec3::new(x, 512, 0)));
    }
}
#[test]
fn noise_cell_cache_preserves_periodic_interpolation() {
    for radius in [16, 19, 127, 10000, MAX_RADIUS] {
        for seed in [42, 0, u32::MAX] {
            let w = World::generate(seed, Settings { radius, wrap: true });
            for (scale, salt) in [
                (96, 123),
                (28, 456),
                (10, 789),
                (7, 991),
                (38, 772),
                (7, 151),
            ] {
                let n = (2 * radius / scale).max(2);
                for x in [-radius, -radius + 1, -1, 0, 1, radius - 1] {
                    let p = IVec2::new(x, -x - 1);
                    let q = (p + IVec2::splat(radius)).as_vec2() * (n as f32 / (2 * radius) as f32);
                    let f = q.fract();
                    let t = f * f * (Vec2::splat(3.) - 2. * f);
                    let cell = q.floor().as_ivec2();
                    let val = |dx, dz| {
                        hash(seed ^ salt, (cell.x + dx) % n, (cell.y + dz) % n) as f32
                            / u32::MAX as f32
                            * 2.
                            - 1.
                    };
                    let row = |z| val(0, z).lerp(val(1, z), t.x);
                    let expected = row(0).lerp(row(1), t.y);
                    for _ in 0..2 {
                        assert_eq!(w.noise(seed, p, scale, salt).to_bits(), expected.to_bits());
                    }
                }
            }
        }
    }
}
#[test]
fn reused_mesh_scratch_isolated_across_sizes_worlds_and_edits() {
    let mut w = World::generate(
        123,
        Settings {
            radius: 19,
            wrap: true,
        },
    );
    w.set(IVec3::new(15, -64, 15), None);
    w.set(IVec3::new(16, MAX_Y, 15), Some(Block::Bricks));
    let other = World::generate(456, default());
    let expected = w.mesh(IVec2::ZERO);
    for far in [false, true] {
        let _ = other.build_mesh::<32>(IVec2::NEG_ONE, far);
        let _ = w.build_mesh::<CHUNK>(IVec2::X, far);
        assert_eq!(World::default().mesh(IVec2::ZERO).count_vertices(), 0);
        let actual = w.mesh(IVec2::ZERO);
        assert!(
            actual.create_packed_vertex_buffer_data()
                == expected.create_packed_vertex_buffer_data()
        );
        assert!(actual.get_index_buffer_bytes() == expected.get_index_buffer_bytes());
    }
}
#[test]
fn dense_chunks_keep_full_index_range() {
    assert!(matches!(compact_indices(vec![65535],65536),Indices::U16(v) if v==[65535]));
    assert!(matches!(compact_indices(vec![65536],65537),Indices::U32(v) if v==[65536]));
}
#[test]
fn max_world_wraps_both_axes_and_generates_near_corner() {
    assert_eq!(Settings::default().radius, 4096 * CHUNK);
    let w = World::generate(
        123,
        Settings {
            radius: MAX_RADIUS,
            wrap: true,
        },
    );
    let p = IVec3::new(MAX_RADIUS, 0, -MAX_RADIUS - 1);
    assert_eq!(
        w.block(p),
        w.block(IVec3::new(-MAX_RADIUS, 0, MAX_RADIUS - 1))
    );
    assert!(w.mesh(IVec2::new(-4096, 4095)).count_vertices() > 0);
}
#[test]
fn snapshot_preserves_wrapped_halo_and_isolated_edits() {
    let mut w = World::generate(
        123,
        Settings {
            radius: 19,
            wrap: true,
        },
    );
    let chunk = IVec2::new(1, 1);
    let p = IVec3::new(18, -30, 18);
    w.set(p, None);
    w.set(p + IVec3::X, None);
    w.set(p + IVec3::Z + IVec3::X, None);
    w.set(IVec3::new(14, -30, 14), None);
    let snap = w.mesh_snapshot(chunk);
    assert_eq!(snap.edits.len(), 3);
    assert_eq!(
        snap.mesh(chunk).count_vertices(),
        w.mesh(chunk).count_vertices()
    );
    w.set(p, Some(Block::Stone));
    assert!(!snap.solid(p));
    assert!(w.solid(p));
}

#[test]
fn wrap_crosses_both_axes_without_losing_fraction() {
    let settings = Settings {
        radius: 10000,
        wrap: true,
    };
    let mut eye = Vec3::new(10000.25, -42., -10000.125);
    assert!(settings.cross(&mut eye));
    assert_eq!(eye, Vec3::new(-9999.75, -42., 9999.875));
    assert!(!settings.cross(&mut eye));
}
#[test]
fn wrapped_edit_updates_both_meshes_and_raycast() {
    let mut w = World {
        settings: Settings {
            radius: 19,
            wrap: true,
        },
        ..default()
    };
    let p = IVec3::new(19, 5, 0);
    w.set(p, Some(Block::Bricks));
    assert_eq!(w.block(IVec3::new(-19, 5, 0)), Some(Block::Bricks));
    assert!(w.dirty.contains(&IVec2::new(1, 0)) && w.dirty.contains(&IVec2::new(-2, 0)));
    assert_eq!(
        w.raycast(Vec3::new(18.5, 5.5, 0.5), Vec3::X, 6.),
        Some((p, p - IVec3::X))
    );
    w.set(p - IVec3::X, Some(Block::Stone));
    for x in [-2, 1] {
        assert_eq!(w.mesh(IVec2::new(x, 0)).count_vertices(), 20);
    }
}
#[test]
fn spawn_has_two_complete_kits_and_support_is_required() {
    for seed in [0, 1, 77, 1234, u32::MAX] {
        let mut w = World::generate(
            seed,
            Settings {
                radius: 16,
                wrap: seed % 2 == 0,
            },
        );
        for side in [-1, 1] {
            for (x, z, b) in [
                (1, -1, Block::Stick),
                (2, -1, Block::Pebble),
                (2, 0, Block::Pebble),
                (1, -2, Block::Tuft),
                (2, -2, Block::Tuft),
                (3, -2, Block::Tuft),
            ] {
                let q = IVec2::new(x * side, z);
                let p = IVec3::new(q.x, w.height(seed, q) + 1, z);
                assert_eq!(w.block(p), Some(b));
                assert!(!w.solid(p));
                w.set(p - IVec3::Y, None);
                assert_eq!(w.block(p), None);
            }
        }
    }
}
#[test]
fn deep_excavation_exposes_six_faces_and_floor_is_fixed() {
    let mut w = World::generate(77, default());
    let vertices = w.mesh(IVec2::ZERO).count_vertices();
    let hole = IVec3::new(7, MIN_Y + 1, 7);
    w.set(hole, None);
    w.set(hole - IVec3::Y, None);
    assert!(w.solid(hole - IVec3::Y));
    assert_eq!(w.mesh(IVec2::ZERO).count_vertices(), vertices + 24);
    w.set(hole, Some(Block::Stone));
    assert!(w.edits.is_empty());
    assert!(w.editable(IVec3::Y * MAX_Y));
    assert!(!w.editable(IVec3::Y * (MAX_Y + 1)));
}
#[test]
fn negative_chunk_coordinates_use_floor() {
    assert_eq!(chunk_of(IVec3::new(-1, 0, -17)), IVec2::new(-1, -2));
}
#[test]
fn adjacent_blocks_hide_internal_faces() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Stone));
    assert_eq!(world.mesh(IVec2::ZERO).count_vertices(), 24);
    world.set(IVec3::X, Some(Block::Stone));
    assert_eq!(world.mesh(IVec2::ZERO).count_vertices(), 24);
}
#[test]
fn boundary_edit_invalidates_neighbor() {
    let mut world = World::default();
    world.set(IVec3::new(15, 1, 2), Some(Block::Stone));
    assert!(world.dirty.contains(&IVec2::X));
}
#[test]
fn ray_hits_and_returns_placement_cell() {
    let mut world = World::default();
    world.set(IVec3::new(3, 1, 0), Some(Block::Stone));
    assert_eq!(
        world.raycast(Vec3::new(0.5, 1.5, 0.5), Vec3::X, 6.),
        Some((IVec3::new(3, 1, 0), IVec3::new(2, 1, 0)))
    );
    assert_eq!(world.raycast(Vec3::new(0.5, 1.5, 0.5), Vec3::X, 2.), None);
    assert_eq!(world.raycast(Vec3::ZERO, Vec3::ZERO, 6.), None);
}
#[test]
fn generated_world_has_solid_surface() {
    let world = World::generate(0, Settings::default());
    let top = world.spawn().y.floor() as i32 - 2;
    assert_eq!(world.block(IVec3::Y * top), Some(Block::Grass));
    assert!(world.solid(IVec3::Y * MIN_Y));
}

#[test]
fn neighboring_chunk_also_hides_shared_face() {
    let mut world = World::default();
    world.set(IVec3::new(15, 2, 0), Some(Block::Stone));
    world.set(IVec3::new(16, 2, 0), Some(Block::Stone));
    assert_eq!(world.mesh(IVec2::ZERO).count_vertices(), 20);
    assert_eq!(world.mesh(IVec2::X).count_vertices(), 20);
}

#[test]
fn ray_traverses_negative_coordinates() {
    let mut world = World::default();
    world.set(IVec3::new(-3, 0, 0), Some(Block::Stone));
    assert_eq!(
        world.raycast(Vec3::splat(0.5), Vec3::NEG_X, 6.),
        Some((IVec3::new(-3, 0, 0), IVec3::new(-2, 0, 0)))
    );
}

#[test]
fn removing_block_restores_exposed_faces() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Stone));
    world.set(IVec3::X, Some(Block::Stone));
    world.set(IVec3::X, None);
    assert!(!world.solid(IVec3::X));
    assert_eq!(world.mesh(IVec2::ZERO).count_vertices(), 24);
}

#[test]
fn grass_and_logs_select_correct_face_textures() {
    assert_eq!(Block::Grass.tile(IVec3::Y), Tile::GrassTop);
    assert_eq!(Block::Grass.tile(IVec3::NEG_Y), Tile::Dirt);
    assert_eq!(Block::Grass.tile(IVec3::X), Tile::GrassSide);
    assert_eq!(Block::Wood.tile(IVec3::Y), Tile::LogTop);
    assert_eq!(Block::Wood.tile(IVec3::NEG_Y), Tile::LogTop);
    assert_eq!(Block::Wood.tile(IVec3::Z), Tile::LogSide);
}

#[test]
fn corner_occlusion_requires_neighbor_geometry() {
    let mut world = World::default();
    assert_eq!(
        corner_light(
            |p| world.block(p),
            IVec3::ZERO,
            IVec3::Y,
            IVec3::X,
            IVec3::Z
        ),
        1.
    );
    world.set(IVec3::Y + IVec3::X, Some(Block::Stone));
    world.set(IVec3::Y + IVec3::Z, Some(Block::Stone));
    assert_eq!(
        corner_light(
            |p| world.block(p),
            IVec3::ZERO,
            IVec3::Y,
            IVec3::X,
            IVec3::Z
        ),
        0.56
    );
}

#[test]
fn corner_edit_invalidates_diagonal_chunk_for_ao() {
    let mut world = World::default();
    world.set(IVec3::new(15, 1, 15), Some(Block::Stone));
    assert!(world.dirty.contains(&IVec2::ONE));
}

#[test]
fn leaves_do_not_hide_opaque_block_faces() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Stone));
    world.set(IVec3::X, Some(Block::Leaves));
    // Five exposed leaf faces each carry one cutout. The shared face has none.
    assert_eq!(world.mesh(IVec2::ZERO).count_vertices(), 44 + 5 * 4);
    assert_eq!(
        world
            .build_mesh::<CHUNK>(IVec2::ZERO, true)
            .count_vertices(),
        44
    );
}

#[test]
fn replacing_deep_stone_cannot_replenish_iron() {
    let mut world = World::generate(42, Default::default());
    let p = (0..15)
        .map(|x| IVec3::new(x, -12, 0))
        .find(|&p| world.has_iron(p))
        .unwrap();
    assert_eq!(world.block(p), Some(Block::Stone));
    world.set(p, None);
    world.set(p, Some(Block::Stone));
    assert!(!world.has_iron(p));
}

#[test]
#[ignore = "manual release benchmark: repeated local block reads"]
fn local_read_benchmark() {
    let mut world = World::generate(123, default());
    world.set(IVec3::new(1, 1, 1), Some(Block::Bricks));
    for _ in 0..5 {
        let t = std::time::Instant::now();
        let mut count = 0;
        for frame in 0..10000 {
            for i in 0..32 {
                let p = IVec3::new(frame / 100 + i % 4 - 2, i % 8 - 4, i / 4 - 3);
                count += usize::from(std::hint::black_box(world.block(p)).is_some());
            }
        }
        println!("local_reads {} {}", count, t.elapsed().as_micros());
    }
}

#[test]
fn terrain_generation_caches_match_uncached_results() {
    for (seed, radius, wrap) in [
        (0, 16, true),
        (0, 19, false),
        (42, 127, true),
        (u32::MAX, 4096, false),
    ] {
        let world = World::generate(seed, Settings { radius, wrap });
        let mut trees = 0;
        for x in -radius - 2..-radius + 34 {
            for z in -radius - 2..-radius + 34 {
                let q = IVec2::new(x, z);
                let Some(root) = world.settings.canonical(IVec3::new(x, 0, z)) else {
                    assert_eq!(world.tree(seed, q), None);
                    continue;
                };
                let pos = root.xz();
                let uncached = world.ground(seed, pos);
                let tree = if pos.abs().max_element() >= 5
                    && hash(seed ^ 9845, pos.x, pos.y).is_multiple_of(22)
                {
                    world.tree_candidate(seed, pos)
                } else {
                    None
                };
                trees += usize::from(tree.is_some());
                for _ in 0..2 {
                    let cached = world.cached_ground(seed, pos);
                    assert_eq!(cached.height, uncached.height);
                    assert_eq!(cached.rocky, uncached.rocky);
                    assert!(cached.features.is_empty());
                    assert_eq!(world.tree(seed, q), tree);
                }
            }
        }
        if radius == 16 {
            assert!(trees > 0);
        }
    }
}

#[test]
fn partial_chunk_owns_only_its_cells_and_respects_the_world_edge() {
    for wrap in [false, true] {
        let mut w = World {
            settings: Settings { radius: 19, wrap },
            ..default()
        };
        w.set(IVec3::new(18, 0, 0), Some(Block::Stone));
        let edge = IVec2::X;
        assert_eq!(w.mesh(edge).count_vertices(), if wrap { 24 } else { 20 });
        w.set(IVec3::new(-19, 0, 0), Some(Block::Stone));
        assert_eq!(w.mesh(edge).count_vertices(), 20);
        assert_eq!(w.build_mesh::<CHUNK>(edge, true).count_vertices(), 20);
    }
}

#[test]
fn cached_columns_follow_settings_world_and_edits() {
    for (seed, radius, wrap) in [
        (0, 16, true),
        (0, 16, false),
        (0, 127, true),
        (42, 127, true),
    ] {
        let mut w = World::generate(seed, Settings { radius, wrap });
        for x in [-16, 0, 15] {
            let p = IVec3::new(x, 0, 15);
            let natural = w.column(p.xz());
            for y in -6..40 {
                assert_eq!(w.block(p + IVec3::Y * y), natural.block(y));
            }
            w.set(p, Some(Block::Bricks));
            assert_eq!(w.block(p), Some(Block::Bricks));
            w.set(p, None);
            assert_eq!(w.block(p), None);
            w.set(p, natural.block(0));
            assert_eq!(w.block(p), natural.block(0));
        }
    }
}
#[test]
fn extreme_coordinates_wrap_without_overflow() {
    let settings = Settings {
        radius: 19,
        wrap: true,
    };
    for x in [i32::MIN, i32::MAX] {
        let pos = settings.canonical(IVec3::new(x, 0, x)).unwrap();
        assert_eq!(i64::from(pos.x), (i64::from(x) + 19).rem_euclid(38) - 19);
    }
}

#[test]
fn solid_cube_collapses_to_six_quads_with_correct_area() {
    let mut world = World::default();
    for x in 0..4 {
        for y in 0..4 {
            for z in 0..4 {
                world.set(IVec3::new(x, y, z), Some(Block::Stone));
            }
        }
    }
    let mesh = world.mesh(IVec2::ZERO);
    assert_eq!(mesh.count_vertices(), 24);
    let points = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let normals = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .unwrap()
        .as_float3()
        .unwrap();
    for (i, q) in points.as_chunks::<4>().0.iter().enumerate() {
        let a = Vec3::from(q[0]);
        assert_eq!(
            (Vec3::from(q[1]) - a).cross(Vec3::from(q[3]) - a),
            Vec3::from(normals[i * 4]) * 16.
        );
    }
}

#[test]
fn far_steps_merge_without_losing_exposed_area() {
    let mut world = World::default();
    for x in 0..4 {
        for (y, z) in [(0, 0), (0, 1), (1, 1)] {
            world.set(IVec3::new(x, y, z), Some(Block::Stone));
        }
    }
    let near = world.mesh(IVec2::ZERO);
    let far = world.build_mesh::<CHUNK>(IVec2::ZERO, true);
    assert!(far.count_vertices() < near.count_vertices());
    for mesh in [near, far] {
        let area: f32 = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|q| {
                let a = Vec3::from(q[0]);
                (Vec3::from(q[1]) - a).cross(Vec3::from(q[3]) - a).length()
            })
            .sum();
        assert_eq!(area, 38.);
    }
}

#[test]
fn far_mesh_omits_scatter_without_changing_the_world() {
    let w = World::generate(123, default());
    let p = IVec2::new(1, -1);
    let stick = IVec3::new(p.x, w.height(123, p) + 1, p.y);
    let k = chunk_of(stick);
    let near = w.mesh(k).count_vertices();
    let far = w.build_mesh::<CHUNK>(k, true).count_vertices();
    assert!(near > far);
    assert_eq!(w.block(stick), Some(Block::Stick));
    assert_eq!(w.mesh(k).count_vertices(), near);
}

#[test]
fn leaf_sprigs_extend_the_silhouette_but_not_the_voxel() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Leaves));
    let mesh = world.mesh(IVec2::ZERO);
    let positions = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    assert_eq!(positions.len(), 48);
    for i in 0..3 {
        assert!(positions.iter().any(|v| v[i] > 1.1));
        assert!(positions.iter().any(|v| v[i] < -0.1));
    }
    assert_eq!(world.block(IVec3::X), None);
    assert_eq!(
        world
            .build_mesh::<CHUNK>(IVec2::ZERO, true)
            .count_vertices(),
        24
    );
}

#[test]
fn stick_target_rotates_with_the_cutout() {
    let mut world = World::default();
    let mut directions = std::collections::HashSet::new();
    for x in -12..12 {
        let p = IVec3::new(x, 1, 0);
        let (up, across) = world.stick_axes(p);
        directions.insert(up.as_ivec3());
        world.set(p, Some(Block::Stick));
        world.set(p - IVec3::Y, Some(Block::Dirt));
        let center = p.as_vec3() + Vec3::new(0.5, 1., 0.5);
        let hit = |offset| world.raycast(center + offset, Vec3::NEG_Y, 3.).unwrap().0;
        assert_eq!(hit((up + across) * 0.32), p);
        assert_eq!(hit((up - across) * 0.32), p - IVec3::Y);
    }
    assert_eq!(directions.len(), 4);
}
#[test]
fn small_pickups_leave_the_edges_of_the_ground_targetable() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Dirt));
    for block in [Block::Pebble, Block::Tuft] {
        world.set(IVec3::Y, Some(block));
        let hit = |x| {
            world
                .raycast(Vec3::new(x, 2., 0.5), Vec3::NEG_Y, 3.)
                .unwrap()
                .0
        };
        assert_eq!(hit(0.5), IVec3::Y);
        assert_eq!(hit(0.02), IVec3::ZERO);
    }
}
