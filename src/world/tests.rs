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
    let mut world = World::benchmark(123, default());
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
    let normals = decoded_normals(&mesh);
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
fn far_mesh_simplifies_scatter_without_changing_the_world() {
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
    for block in [Block::Pebble, Block::Flint, Block::Tuft] {
        world.set(IVec3::Y, Some(block));
        let hit = |x| {
            world
                .raycast(Vec3::new(x, 2., 0.5), Vec3::NEG_Y, 3.)
                .unwrap()
                .0
        };
        assert_eq!(hit(0.5), IVec3::Y);
        let edge = match block {
            Block::Pebble => 0.28,
            Block::Flint => 0.32,
            _ => 0.10,
        };
        assert_eq!(hit(edge), IVec3::ZERO);
        assert_eq!(hit(0.02), IVec3::ZERO);
    }
}

#[test]
fn thin_trunk_and_branch_share_their_rendered_bounds() {
    let mut world = World::default();
    let top = IVec3::Y * 2;
    let branch = IVec3::new(1, 1, 0);
    for p in [IVec3::ZERO, IVec3::Y, top, branch] {
        world.set(p, Some(Block::Wood));
        world.forest.owned.insert(p, (IVec3::ZERO, 0));
    }
    let behind = top + IVec3::X;
    world.set(behind, Some(Block::Stone));
    let side = Vec3::new(-1., 2.5, 0.1);
    let center = Vec3::new(-1., 2.5, 0.5);
    assert_eq!(world.raycast(side, Vec3::X, 3.), Some((behind, top)));
    assert_eq!(world.raycast(center, Vec3::X, 1.3), None);
    assert_eq!(
        world.raycast(center, Vec3::X, 1.4),
        Some((top, top - IVec3::X))
    );
    for x in [0.9, 1.3] {
        assert!(world.solid_at(Vec3::new(x, 1.5, 0.5)).is_some());
        assert!(world.solid_at(Vec3::new(x, 1.85, 0.5)).is_none());
    }
    world.set(top, Some(Block::Wood));
    assert_eq!(
        world.raycast(side, Vec3::X, 1.1),
        Some((top, top - IVec3::X))
    );
}

#[test]
fn low_logs_use_the_hit_face_and_work_across_the_seam() {
    let mut world = World::default();
    world.settings.radius = 16;
    world.set(IVec3::ZERO, Some(Block::FallenX));
    let eye = Vec3::new(0.5, 0.95, -0.1);
    // The ray enters from the side but strikes the top.
    assert_eq!(
        world.raycast(eye, Vec3::Z - Vec3::Y, 2.),
        Some((IVec3::ZERO, IVec3::Y))
    );
    assert!(!world.obstructed(Vec3::new(0.5, 0.7, -1.), Vec3::Z * 3.));
    assert!(world.obstructed(Vec3::new(0.5, 0.6, -1.), Vec3::Z * 3.));
    let alias = IVec3::X * 16;
    world.set(-alias, Some(Block::FallenZ));
    let from = Vec3::new(15.5, 0.5, 0.5);
    assert_eq!(world.raycast(from, Vec3::X, 0.6), None);
    assert_eq!(
        world.raycast(from, Vec3::X, 0.7),
        Some((alias, alias - IVec3::X))
    );
    assert!(world.solid_at(from + Vec3::X).is_some());
}

#[test]
fn rays_skip_corner_touches_and_blocks_behind_the_origin() {
    let mut world = World::default();
    world.set(IVec3::X, Some(Block::Stone));
    let diagonal = IVec3::X + IVec3::Z;
    let ray = |w: &World| w.raycast(Vec3::splat(0.5), diagonal.as_vec3(), 3.);
    assert_eq!(ray(&world), None);
    world.set(diagonal, Some(Block::Stone));
    assert_eq!(ray(&world).unwrap().0, diagonal);
    world.set(IVec3::ZERO, Some(Block::Stone));
    assert_eq!(
        world.raycast(Vec3::new(0., 0.5, 0.5), Vec3::NEG_X, 1.),
        None
    );
}

#[test]
fn a_pickup_is_targetable_but_does_not_block_sight() {
    let mut world = World::default();
    world.set(IVec3::ZERO, Some(Block::Pebble));
    let eye = Vec3::new(0.5, 1., 0.5);
    assert_eq!(world.raycast(eye, Vec3::NEG_Y, 2.).unwrap().0, IVec3::ZERO);
    assert!(!world.obstructed(eye, Vec3::NEG_Y * 2.));
    world.set(IVec3::NEG_Y, Some(Block::Stone));
    assert!(world.obstructed(eye, Vec3::NEG_Y * 2.));
}

#[test]
fn exposed_strata_touch_the_surface_on_steep_terrain() {
    // Look at the actual cliff faces in the "cliffs" smoke scene.
    let w = World::generate(0, default());
    let mut rocks = Vec::new();
    let mut max_drop = 0;
    for x in -406..=-374 {
        for z in -610..=-586 {
            let p = IVec2::new(x, z);
            let col = w.ground(0, p);
            let high = col.height.unwrap();
            let low = w.height(0, p + IVec2::Y);
            max_drop = max_drop.max(high - low);
            if high >= 16 && high - low >= 5 {
                assert!(col.block(high).is_some_and(Block::rock));
            }
            for y in low + 1..=high {
                let b = col.block(y).unwrap();
                if b.rock() && !rocks.contains(&b) {
                    rocks.push(b);
                }
            }
        }
    }
    assert!(max_drop >= 8);
    assert!(rocks.len() >= 3, "{rocks:?}");
}

#[test]
fn ranges_leave_building_space_and_form_tall_cliffs() {
    let mut rocks = [false; 4];
    for seed in [0, 42, 789, u32::MAX] {
        let w = World::generate(seed, default());
        let mut summit = (0, IVec2::ZERO);
        let mut deepest = 0;
        let (mut land, mut gentle, mut cliffs) = (0, 0, 0);
        for x in (-1536..1536).step_by(9) {
            for z in (-1536..1536).step_by(9) {
                let p = IVec2::new(x, z);
                let col = w.ground(seed, p);
                let h = col.height.unwrap();
                assert!((MIN_Y + 32..=MAX_Y - 32).contains(&h));
                deepest = deepest.min(h);
                if h <= SEA {
                    continue;
                }
                land += 1;
                if h > summit.0 {
                    summit = (h, p);
                }
                let slope = (h - w.height(seed, p + IVec2::X)).abs();
                cliffs += usize::from(slope >= 5);
                gentle += usize::from(slope <= 1 && (h - w.height(seed, p + IVec2::Y)).abs() <= 1);
                for (i, b) in [
                    Block::Granite,
                    Block::Basalt,
                    Block::Limestone,
                    Block::Slate,
                ]
                .into_iter()
                .enumerate()
                {
                    rocks[i] |= col.block(h) == Some(b);
                }
            }
        }
        println!(
            "seed {seed}: summit {summit:?}, bed {deepest}, land {land}, gentle {gentle}, cliffs {cliffs}"
        );
        assert!(summit.0 > 250 && deepest < -30);
        assert!(gentle * 4 > land * 3 && cliffs > 80);
        // The small starter kits stay on dry terrain, the rest is natural.
        for x in -3..=3 {
            for z in -3..=3 {
                assert_eq!(w.height(seed, IVec2::new(x, z)), 3);
            }
        }
    }
    assert!(rocks.into_iter().all(|found| found));
}

#[test]
fn alpine_snapshots_match_map_blocks_and_both_lods() {
    let w = World::generate(0, default());
    let p = IVec2::new(-825, 156);
    let (h, b) = w.habitat(p).unwrap();
    assert!(h > 300 && b == Biome::Peaks);
    let top = IVec3::new(p.x, h, p.y);
    let chunk = chunk_of(top);
    let snap = w.mesh_snapshot(chunk);
    assert_eq!(snap.habitat(p), Some((h, b)));
    assert_eq!(w.map_surface(p), Some((h, w.block(top).unwrap(), b)));
    assert!(snap.water_mesh(chunk).is_none());
    for far in [false, true] {
        let mesh = snap.build_mesh::<CHUNK>(chunk, far);
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert!(vertices.iter().any(|v| v[1] == (h + 1) as f32));
        assert!(
            vertices
                .iter()
                .all(|v| (MIN_Y as f32..=(MAX_Y + 1) as f32).contains(&v[1]))
        );
        assert_eq!(
            mesh.count_vertices(),
            w.build_mesh::<CHUNK>(chunk, far).count_vertices()
        );
    }
}

#[test]
fn terrain_beyond_the_start_has_building_plots() {
    for seed in [0, 42, 123, 789, u32::MAX] {
        let w = World::generate(seed, default());
        let mut plots = 0;
        for x in (-512..512).step_by(32) {
            for z in (-512..512).step_by(32) {
                let p = IVec2::new(x, z);
                let Some((h, Biome::Meadow)) = w.habitat(p) else {
                    continue;
                };
                if p.length_squared() < 128 * 128 {
                    continue;
                }
                let mut low = h;
                let mut high = h;
                let gentle = (-5..=5).all(|dx| {
                    (-5..=5).all(|dz| {
                        let col = w.cached_ground(seed, p + IVec2::new(dx, dz));
                        let y = col.height.unwrap();
                        low = low.min(y);
                        high = high.max(y);
                        high - low <= 2 && col.block(y) == Some(Block::Grass)
                    })
                });
                if gentle {
                    plots += 1;
                }
            }
        }
        println!("seed {seed}: {plots} gentle 11x11 meadow plots");
        assert!(plots >= 12);
    }
}

#[test]
fn previous_highlands_preserve_the_level_home_site_and_new_mountains_reach_400() {
    for seed in [0, 1, 42, 123, 789, u32::MAX] {
        for radius in [64, MAX_RADIUS] {
            let mut w = World::generate(seed, Settings { radius, wrap: true });
            w.generator = Generator::Broad;
            for x in -11..=11 {
                for z in -11..=11 {
                    let p = IVec2::new(x, z);
                    assert_eq!(w.map_surface(p), Some((3, Block::Grass, Biome::Meadow)));
                    assert_eq!(w.water_depth(p), 0);
                    if x.abs() <= 8 && (1..=11).contains(&z) {
                        assert!(w.block(IVec3::new(x, 4, z)).is_none());
                    }
                    for y in -2..=3 {
                        assert!(w.solid(IVec3::new(x, y, z)));
                    }
                }
            }
        }
    }
    let w = World::generate(0, default());
    let peak = IVec2::new(-825, 147);
    assert_eq!(w.habitat(peak), Some((400, Biome::Peaks)));
    assert!(w.solid(IVec3::new(peak.x, 400, peak.y)));
    assert!(!w.solid(IVec3::new(peak.x, 401, peak.y)));
}

#[test]
fn cave_faces_reach_the_floor_in_both_mesh_lods() {
    let mut w = World::generate(0, default());
    let p = IVec3::new(578, -255, -401);
    assert_eq!(w.block(p), None);
    assert!(!w.has_iron(p));
    assert_eq!(w.block(p - IVec3::Y), Some(Block::Bedrock));
    assert_eq!(w.block(p - IVec3::Y * 2), None);
    let k = chunk_of(p);
    for edit in [None, Some(Block::Bricks), None] {
        w.set(p, edit);
        let snap = w.mesh_snapshot(k);
        assert_eq!(snap.block(p), edit);
        for far in [false, true] {
            let mesh = snap.build_mesh::<CHUNK>(k, far);
            let xyz = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let normals = decoded_normals(&mesh);
            let target = p.as_vec3() + Vec3::new(0.5, f32::from(edit.is_some()), 0.5);
            assert!(
                xyz.as_chunks::<4>()
                    .0
                    .iter()
                    .zip(normals.as_chunks::<4>().0)
                    .any(|(face, n)| {
                        let [a, _, b, _] = face.map(Vec3::from);
                        n[0] == Vec3::Y.to_array()
                            && a.y == target.y
                            && a.min(b).cmple(target).all()
                            && a.max(b).cmpge(target).all()
                    }),
                "floor missing at {target}, far={far}"
            );
        }
    }
    assert!(w.edits.is_empty());
}

#[test]
fn wrapped_cave_mesh_matches_exposed_voxels_after_edits() {
    // At a partial chunk boundary a cave wall can live across the world seam.
    let mut w = World::generate(
        42,
        Settings {
            radius: 19,
            wrap: true,
        },
    );
    let edge = IVec3::new(18, -128, 4);
    w.set(edge, None);
    w.set(edge + IVec3::X, Some(Block::Bricks));
    w.set(edge + IVec3::Y, None);
    w.set(edge + IVec3::X + IVec3::Y, None);
    let directions = [
        IVec3::X,
        IVec3::Y,
        IVec3::Z,
        IVec3::NEG_X,
        IVec3::NEG_Y,
        IVec3::NEG_Z,
    ];
    for k in [IVec2::X, IVec2::new(-2, 0)] {
        let snapshot = w.mesh_snapshot(k);
        let mut expected = HashSet::new();
        let base = k * CHUNK;
        for x in base.x.max(-19)..(base.x + CHUNK).min(19) {
            for z in 0..CHUNK {
                for y in MIN_Y..=-40 {
                    let p = IVec3::new(x, y, z);
                    if w.solid(p) {
                        for d in directions {
                            if y + d.y >= MIN_Y && !w.solid(p + d) {
                                expected.insert((p, d));
                            }
                        }
                    }
                }
            }
        }
        assert!(!expected.is_empty());
        for far in [false, true] {
            let mesh = snapshot.build_mesh::<CHUNK>(k, far);
            let xyz = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let normals = decoded_normals(&mesh);
            let mut remaining = expected.clone();
            for (face, n) in xyz
                .as_chunks::<4>()
                .0
                .iter()
                .zip(normals.as_chunks::<4>().0)
            {
                let a = Vec3::from(face[0]);
                if a.y > -35. {
                    continue;
                }
                let u = Vec3::from(face[1]) - a;
                let v = Vec3::from(face[3]) - a;
                let normal = Vec3::from(n[0]);
                for i in 0..u.length() as i32 {
                    for j in 0..v.length() as i32 {
                        let p = (a
                            + u.normalize() * (i as f32 + 0.5)
                            + v.normalize() * (j as f32 + 0.5)
                            - 0.5 * normal)
                            .floor()
                            .as_ivec3();
                        if p.y <= -40 {
                            assert!(
                                remaining.remove(&(p, normal.as_ivec3())),
                                "{p} {normal}, far={far}"
                            );
                        }
                    }
                }
            }
            assert!(
                remaining.is_empty(),
                "missing {:?} far={far}",
                remaining.iter().next()
            );
        }
    }
}

#[test]
fn drinking_requires_visible_water_in_reach() {
    let mut w = World::generate(0, default());
    let wet = Vec3::new(-5.5, -0.5, -30.5);
    let above = Transform::from_translation(wet + 3. * Vec3::Y).looking_at(wet, Vec3::Z);
    assert!(w.can_drink(&above));
    assert!(w.can_drink(&Transform::from_translation(wet)));
    assert!(!w.can_drink(&Transform::from_translation(above.translation)));
    assert!(
        !w.can_drink(&Transform::from_translation(wet + 6. * Vec3::Y).looking_at(wet, Vec3::Z))
    );
    for height in [0, 1, 2] {
        let p = wet.floor().as_ivec3() + height * IVec3::Y;
        w.set(p, Some(Block::Bricks));
        assert!(!w.can_drink(&above));
        w.set(p, None);
        assert!(w.can_drink(&above));
    }
    assert!(!w.can_drink(&Transform::from_xyz(0.5, 2., 0.5).looking_to(Vec3::NEG_Y, Vec3::Z)));
}

fn decoded_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    let Some(bevy::mesh::VertexAttributeValues::Snorm8x4(normals)) =
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("missing packed normals")
    };
    normals
        .iter()
        .map(|&[x, y, z, _]| [x, y, z].map(|v| f32::from(v) / 127.))
        .collect()
}

#[test]
fn split_caves_retain_faces_and_keep_surface_bounds_compact() {
    let mut w = World::generate(123, default());
    let k = IVec2::ZERO;
    for y in -70..-66 {
        w.set(IVec3::new(4, y, 4), None);
    }
    for far in [false, true] {
        let full = w.build_mesh::<CHUNK>(k, far);
        let TerrainLayers {
            surface,
            deep,
            field,
            ..
        } = w.terrain_layers(k, far);
        let deep = deep.expect("excavated cross-section");
        let positions = |m: &Mesh| {
            m.attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
                .to_vec()
        };
        let top = positions(&surface);
        let bottom = positions(&deep);
        assert!(top.iter().all(|p| p[1] >= -68.));
        assert!(bottom.iter().all(|p| p[1] <= -68.));
        let plants = field.as_ref().map(positions).unwrap_or_default();
        assert_eq!(
            top.len() + bottom.len() + plants.len(),
            full.count_vertices()
        );
        assert_eq!(full.get_vertex_buffer_size(), full.count_vertices() * 24);
        let sorted = |v: Vec<[f32; 3]>| {
            let mut points = v
                .into_iter()
                .map(|p| p.map(f32::to_bits))
                .collect::<Vec<_>>();
            points.sort_unstable();
            points
        };
        assert_eq!(
            sorted(positions(&full)),
            sorted([top, bottom, plants].concat())
        );
    }
}

#[test]
fn occluders_only_cover_opaque_rock_after_mining_and_on_non_aligned_seams() {
    let mut w = World::generate(
        123,
        Settings {
            radius: 93,
            wrap: true,
        },
    );
    for y in -50..=4 {
        w.set(IVec3::new(4, y, -14), None);
    }
    let mut count = 0;
    for key in [
        IVec2::NEG_Y,
        IVec2::new(5, 0),
        IVec2::new(-6, 1),
        IVec2::new(-3, -3),
    ] {
        let snapshot = w.mesh_snapshot(key);
        for slab in snapshot.terrain_layers(key, false).slabs {
            let lo = slab.min().as_ivec3();
            let hi = slab.max().as_ivec3();
            assert!(lo.cmpge(IVec3::new(-93, MIN_Y, -93)).all());
            assert!(hi.cmple(IVec3::new(93, MAX_Y + 1, 93)).all());
            count += 1;
            for x in lo.x..hi.x {
                for z in lo.z..hi.z {
                    let q = IVec2::new(x, z);
                    let col = w.column(q);
                    for y in lo.y..hi.y {
                        assert!(col.block(y).is_some_and(Block::solid));
                        assert!(!w.edits.get(&q).is_some_and(|e| e.contains_key(&y)));
                    }
                }
            }
        }
    }
    assert!(count >= 6);
}

#[test]
fn starting_ground_is_wild_but_safe_and_picking_a_small_tuft_removes_all_its_blades() {
    for seed in [0, 42, 123, 789, u32::MAX] {
        let mut world = World::generate(seed, default());
        let eye = world.spawn();
        assert_eq!(eye, Vec3::new(0.5, 5.65, 0.5));
        assert!(!world.submerged(eye));
        let short = (-8..=8)
            .flat_map(|x| (4..=11).map(move |z| IVec2::new(x, z)))
            .find_map(|q| {
                let p = IVec3::new(q.x, world.height(seed, q) + 1, q.y);
                (world.block(p) == Some(Block::Tuft) && world.plant_size(p, Block::Tuft).y < 0.35)
                    .then_some(p)
            })
            .expect("natural grass where the empty oval used to be");
        let p = short.as_vec3() + Vec3::new(0.5, 0.65, 0.5);
        assert!(matches!(world.target(p,Vec3::NEG_Y,1.),Some((q,_,Block::Tuft)) if q==short));
        let key = chunk_of(short);
        let count = |world: &World, far| {
            world
                .terrain_layers(key, far)
                .field
                .unwrap()
                .count_vertices()
        };
        let before = [count(&world, false), count(&world, true)];
        world.set(short, None);
        assert_eq!(world.block(short), None);
        assert_eq!(world.mesh_snapshot(key).block(short), None);
        assert_eq!([count(&world, false) + 8, count(&world, true) + 4], before);
        assert_eq!(world.target(p, Vec3::NEG_Y, 1.).unwrap().2, Block::Grass);
    }
}
