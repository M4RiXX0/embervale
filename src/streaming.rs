use crate::{TerrainMaterial, game, graphics, player, world};
use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};
use std::collections::{HashMap, HashSet, VecDeque};

struct Upload {
    key: IVec2,
    mesh: Mesh,
    water: Option<Mesh>,
    bytes: usize,
}

// CPU-side geometry submitted to Bevy; this is not GPU timing or VRAM.
fn upload_budget(frame_ms: f32, loading: bool) -> usize {
    if loading {
        usize::MAX
    } else if frame_ms > 1000. / 60. {
        1024 * 1024
    } else if frame_ms < 1000. / 90. {
        2 * 1024 * 1024
    } else {
        1536 * 1024
    }
}

fn fits_budget(used: usize, next: usize, budget: usize) -> bool {
    // A single large build must make progress even under sustained load.
    used == 0 || used.saturating_add(next) <= budget
}

#[derive(Resource, Default)]
pub struct ChunkEntities {
    instances: HashMap<(IVec2, IVec2), Entity>,
    meshes: HashMap<IVec2, Handle<Mesh>>,
    water: HashMap<IVec2, Handle<Mesh>>,
    copies: HashMap<IVec2, Vec<IVec2>>,
    visible: HashSet<(IVec2, IVec2)>,
    last: Option<(IVec2, i32, bool)>,
    queue: Vec<IVec2>,
    running: HashMap<IVec2, Task<(Mesh, Option<Mesh>)>>,
    pending: VecDeque<Upload>,
    uploaded: usize,
    initial_load_done: bool,
    forward: Vec2,
    stale: HashSet<IVec2>,
    distant: HashSet<IVec2>,
    bytes: HashMap<IVec2, usize>,
}
// Split the view into canonical chunks and translated copies. A seam may
// cut a chunk in half, so offsets are measured in blocks, not chunks.
fn visible_axis(center: i32, settings: world::Settings, distance: i32) -> Vec<(i32, i32)> {
    let r = settings.radius;
    let mut result = Vec::new();
    let mut x = (center - distance) * world::CHUNK;
    let end = (center + distance + 1) * world::CHUNK;
    if !settings.wrap {
        x = x.max(-r);
    }
    while x < end && (settings.wrap || x < r) {
        let local = (x + r).rem_euclid(2 * r) - r;
        let chunk = local.div_euclid(world::CHUNK);
        result.push((chunk, x - local));
        x += ((chunk + 1) * world::CHUNK).min(r) - local;
    }
    result
}
#[test]
fn view_distance_counts_unique_meshes_not_loop_copies() {
    for (radius, wrap, distance, expected) in [
        (512, false, 5, 121),
        (512, false, 2, 25),
        (16, true, 10, 4),
        (19, false, 5, 16),
    ] {
        let axis = visible_axis(0, world::Settings { radius, wrap }, distance);
        let unique = axis
            .iter()
            .map(|(chunk, _)| chunk)
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(unique.len().pow(2), expected);
    }
}
#[test]
fn seam_instances_cover_each_visible_cell_once() {
    for radius in [16, 19, 32, 101, 10000] {
        let center = radius / world::CHUNK;
        let distance = 4;
        let axis = visible_axis(center, world::Settings { radius, wrap: true }, distance);
        for x in (center - distance) * world::CHUNK..(center + distance + 1) * world::CHUNK {
            assert_eq!(
                axis.iter()
                    .filter(|&&(chunk, shift)| {
                        let local = x - shift;
                        (-radius..radius).contains(&local)
                            && local.div_euclid(world::CHUNK) == chunk
                    })
                    .count(),
                1
            );
        }
    }
}

// Test the minimum gap between two chunk footprints, not their centers.
// The player may stand anywhere within the center chunk between replans.
fn in_view(delta: IVec2, distance: i32) -> bool {
    let gap = (delta.abs() - IVec2::splat(world::CHUNK)).max(IVec2::ZERO);
    gap.length_squared() < (distance * world::CHUNK).pow(2)
}

fn loop_shift(previous: IVec2, current: IVec2, settings: world::Settings) -> IVec2 {
    if !settings.wrap {
        return IVec2::ZERO;
    }
    let mut shift = (current - previous) * world::CHUNK;
    for v in [&mut shift.x, &mut shift.y] {
        *v = if v.abs() > settings.radius {
            v.signum() * 2 * settings.radius
        } else {
            0
        };
    }
    shift
}

impl ChunkEntities {
    pub fn progress(&self) -> (usize, usize) {
        (self.meshes.len() - self.stale.len(), self.copies.len())
    }
    pub fn in_camera(&self, visible: &bevy::camera::visibility::VisibleEntities) -> (usize, usize) {
        let meshes = visible.get(std::any::TypeId::of::<Mesh3d>());
        let ids: HashSet<_> = meshes.iter().copied().collect();
        (
            self.instances.values().filter(|e| ids.contains(*e)).count(),
            self.instances.len(),
        )
    }
    pub fn geometry_bytes(&self) -> usize {
        self.bytes.values().sum()
    }
    pub fn ready(&self) -> bool {
        let (done, total) = self.progress();
        total != 0 && done == total
    }
    pub fn stats(
        &self,
        locale: &crate::i18n::Locale,
        visible: Option<&bevy::camera::visibility::VisibleEntities>,
    ) -> String {
        let (done, total) = self.progress();
        locale.format(
            "debug.meshes",
            &[
                ("done", &(done)),
                ("total", &(total)),
                ("copies", &(self.instances.len())),
                ("visible", &visible.map_or(0, |v| self.in_camera(v).0)),
                ("tasks", &(self.running.len())),
                ("queue", &(self.queue.len())),
                ("pending", &self.pending.len()),
                ("uploaded", &self.uploaded.div_ceil(1024)),
                (
                    "memory",
                    &(format_args!("{:.1}", self.geometry_bytes() as f64 / 1048576.)),
                ),
            ],
        )
    }
    fn plan(
        &mut self,
        center: IVec2,
        distance: i32,
        quality: bool,
        settings: world::Settings,
        dirty: &HashSet<IVec2>,
    ) {
        // Edits without camera movement only invalidate affected tasks. Keep the
        // previous distance order and prioritize the replacement meshes.
        if self.last == Some((center, distance, quality)) {
            self.pending.retain(|u| !dirty.contains(&u.key));
            self.queue.retain(|k| {
                !dirty.contains(k) && (!self.meshes.contains_key(k) || self.stale.contains(k))
            });
            for &k in dirty {
                if !self.copies.contains_key(&k) {
                    continue;
                }
                self.running.remove(&k);
                if self.meshes.contains_key(&k) {
                    self.stale.insert(k);
                }
                self.queue.push(k);
            }
            return;
        }
        let reset_detail = self.last.is_none_or(|(_, _, q)| q != quality);
        {
            self.copies.clear();
            self.visible.clear();
            let zs = visible_axis(center.y, settings, distance);
            for (x, dx) in visible_axis(center.x, settings, distance) {
                for &(z, dz) in &zs {
                    let k = IVec2::new(x, z);
                    let shift = IVec2::new(dx, dz);
                    if in_view((k - center) * world::CHUNK + shift, distance) {
                        self.visible.insert((k, shift));
                        self.copies.entry(k).or_default().push(shift);
                    }
                }
            }
            self.last = Some((center, distance, quality));
        }
        // A shared mesh must be detailed for the closest wrapped instance.
        // Hysteresis prevents rebuilding the same ring on every border crossing.
        self.distant.retain(|k| self.copies.contains_key(k));
        for (&k, offsets) in &self.copies {
            let was_far = self.distant.contains(&k);
            let cutoff = match (quality, was_far && !reset_detail) {
                (true, false) => 6,
                (true, true) | (false, false) => 4,
                (false, true) => 3,
            };
            let far = offsets
                .iter()
                .all(|shift| !in_view((k - center) * world::CHUNK + *shift, cutoff));
            if far != was_far {
                if far {
                    self.distant.insert(k);
                } else {
                    self.distant.remove(&k);
                }
                self.running.remove(&k);
                self.pending.retain(|u| u.key != k);
                if self.meshes.contains_key(&k) {
                    self.stale.insert(k);
                }
            }
        }
        // A task owns its snapshot. Dropping its handle removes the only way
        // to publish an obsolete result, even if it is already finished.
        self.running
            .retain(|k, _| self.copies.contains_key(k) && !dirty.contains(k));
        self.pending
            .retain(|u| self.copies.contains_key(&u.key) && !dirty.contains(&u.key));
        self.water.retain(|k, _| self.copies.contains_key(k));
        self.meshes.retain(|k, _| self.copies.contains_key(k));
        self.bytes.retain(|k, _| self.copies.contains_key(k));
        self.stale.retain(|k| self.meshes.contains_key(k));
        self.stale.extend(
            dirty
                .iter()
                .filter(|k| self.meshes.contains_key(k))
                .copied(),
        );
        self.queue.clear();
        self.queue.extend(
            self.copies
                .keys()
                .filter(|k| {
                    !self.running.contains_key(k)
                        && !self.pending.iter().any(|u| u.key == **k)
                        && (!self.meshes.contains_key(k) || self.stale.contains(k))
                })
                .copied(),
        );
        let forward = self.forward;
        // Prioritize edits and nearby chunks. Bias equal-distance rings towards the view.
        self.queue.sort_by_cached_key(|k| {
            let d = self.copies[k]
                .iter()
                .map(|offset| {
                    let delta = (*k - center) * world::CHUNK + *offset;
                    (
                        delta.length_squared(),
                        -(delta.as_vec2().dot(forward) * 100.) as i32,
                    )
                })
                .min()
                .unwrap();
            std::cmp::Reverse((!self.stale.contains(k), d))
        });
    }
    fn place(
        &mut self,
        k: IVec2,
        commands: &mut Commands,
        material: &TerrainMaterial,
        replace: bool,
    ) {
        let mesh = &self.meshes[&k];
        for &shift in &self.copies[&k] {
            let id = if let Some(&id) = self.instances.get(&(k, shift)) {
                if !replace {
                    continue;
                }
                // A new mesh may extend beyond the previous culling bounds.
                commands
                    .entity(id)
                    .despawn_related::<Children>()
                    .insert(Mesh3d(mesh.clone()))
                    .remove::<bevy::camera::primitives::Aabb>();
                id
            } else {
                let id = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.1.clone()),
                        Transform::from_xyz(shift.x as f32, 0., shift.y as f32),
                    ))
                    .id();
                self.instances.insert((k, shift), id);
                id
            };
            if let Some(water) = self.water.get(&k) {
                commands.entity(id).with_child((
                    Mesh3d(water.clone()),
                    MeshMaterial3d(material.2.clone()),
                    bevy::light::NotShadowCaster,
                ));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rebuild_chunks(
    time: Res<Time<Real>>,
    graphics: Res<graphics::Graphics>,
    mut commands: Commands,
    mut world: ResMut<world::World>,
    mut cache: ResMut<ChunkEntities>,
    mut meshes: ResMut<Assets<Mesh>>,
    material: Res<TerrainMaterial>,
    camera: Single<&Transform, With<player::Player>>,
    session: Res<game::Session>,
    menu: Res<crate::menu::Menu>,
) {
    if session.menu {
        if cache.last.is_some() {
            for (_, entity) in cache.instances.drain() {
                commands.entity(entity).despawn();
            }
            *cache = default();
        }
        return;
    }
    let center = world::chunk_of(camera.translation.floor().as_ivec3());
    let moved = cache.last != Some((center, graphics.distance, graphics.quality));
    if !moved
        && world.dirty.is_empty()
        && cache.pending.is_empty()
        && cache.queue.is_empty()
        && cache.running.is_empty()
        && cache.uploaded == 0
    {
        return;
    }
    cache.uploaded = 0;
    if moved || !world.dirty.is_empty() {
        let shift = cache.last.map_or(IVec2::ZERO, |(old, _, _)| {
            loop_shift(old, center, world.settings)
        });
        cache.forward = camera.forward().xz();
        cache.plan(
            center,
            graphics.distance,
            graphics.quality,
            world.settings,
            &world.dirty,
        );
        world.dirty.clear();
        if moved {
            let cache = &mut *cache;
            // Translate existing copies with the camera when it wraps. No
            // despawn/respawn storm, even for thousands of repeated tiles.
            if shift != IVec2::ZERO {
                cache.instances = cache
                    .instances
                    .drain()
                    .map(|((k, offset), id)| {
                        let new = offset + shift;
                        if cache.visible.contains(&(k, new)) {
                            commands.entity(id).insert(Transform::from_xyz(
                                new.x as f32,
                                0.,
                                new.y as f32,
                            ));
                        }
                        ((k, new), id)
                    })
                    .collect();
            }
            cache.instances.retain(|key, id| {
                if cache.visible.contains(key) {
                    return true;
                }
                commands.entity(*id).despawn();
                false
            });
            // Only wrapped copies can need additional instances for retained meshes.
            if world.settings.wrap {
                let missing: Vec<_> = cache
                    .copies
                    .iter()
                    .filter_map(|(&k, offsets)| {
                        (cache.meshes.contains_key(&k)
                            && offsets
                                .iter()
                                .any(|&offset| !cache.instances.contains_key(&(k, offset))))
                        .then_some(k)
                    })
                    .collect();
                for k in missing {
                    cache.place(k, &mut commands, &material, false);
                }
            }
        }
    }
    if cache.running.is_empty() && cache.queue.is_empty() && cache.pending.is_empty() {
        return;
    }
    let pool = AsyncComputeTaskPool::get();
    let loading = menu.page == crate::menu::Page::Loading || !cache.initial_load_done;
    let limit = if loading {
        (pool.thread_num() * 4).clamp(4, 16)
    } else {
        (pool.thread_num() * 2).clamp(2, 8)
    };
    let budget = upload_budget(time.delta_secs() * 1000., loading);
    let cache = &mut *cache;
    cache.running.retain(|&key, task| {
        if let Some((mesh, water)) = check_ready(task) {
            let bytes = water.as_ref().map_or(0, |w| {
                w.get_vertex_buffer_size() + w.get_index_buffer_bytes().map_or(0, <[u8]>::len)
            }) + mesh.get_vertex_buffer_size()
                + mesh.get_index_buffer_bytes().map_or(0, <[u8]>::len);
            cache.pending.push_back(Upload {
                key,
                mesh,
                water,
                bytes,
            });
            false
        } else {
            true
        }
    });
    while let Some(next) = cache.pending.front() {
        if !fits_budget(cache.uploaded, next.bytes, budget) {
            break;
        }
        let Upload {
            key,
            mesh,
            water,
            bytes,
        } = cache.pending.pop_front().unwrap();
        cache.uploaded += bytes;
        cache.bytes.insert(key, bytes);
        cache.meshes.insert(key, meshes.add(mesh));
        if let Some(water) = water {
            cache.water.insert(key, meshes.add(water));
        } else {
            cache.water.remove(&key);
        }
        cache.stale.remove(&key);
        cache.place(key, &mut commands, &material, true);
    }
    if !cache.initial_load_done && cache.ready() {
        cache.initial_load_done = true;
    }
    while cache.running.len() + cache.pending.len() < limit {
        let Some(k) = cache.queue.pop() else {
            break;
        };
        let snapshot = world.mesh_snapshot(k);
        let far = cache.distant.contains(&k);
        cache.running.insert(
            k,
            pool.spawn(async move {
                (
                    snapshot.build_mesh::<{ world::CHUNK }>(k, far),
                    snapshot.water_mesh(k),
                )
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_quality_replans_detail_without_moving() {
        let mut cache = ChunkEntities::default();
        for quality in [false, true, false] {
            cache.plan(IVec2::ZERO, 12, quality, default(), &HashSet::new());
            assert!(!cache.distant.contains(&IVec2::ZERO));
            assert_eq!(cache.distant.contains(&(IVec2::X * 5)), !quality);
            assert!(cache.distant.contains(&(IVec2::X * 9)));
        }
    }
    #[test]
    fn upload_budget_adapts_and_never_starves_a_large_chunk() {
        let low = upload_budget(19., false);
        let mid = upload_budget(13., false);
        assert!(low < mid && mid < upload_budget(7., false));
        assert!(fits_budget(0, low * 2, low));
        assert!(!fits_budget(low, 1, low));
        assert!(fits_budget(low, 1, upload_budget(30., true)));
    }
    #[test]
    fn waiting_mesh_is_not_duplicated_or_published_after_an_edit_or_lod_change() {
        let mut c = ChunkEntities {
            forward: Vec2::X,
            ..default()
        };
        let empty = HashSet::new();
        let k = IVec2::X;
        c.plan(IVec2::ZERO, 12, true, default(), &empty);
        assert_eq!(c.queue.pop(), Some(IVec2::ZERO));
        assert_eq!(c.queue.pop(), Some(k));
        let upload = || Upload {
            key: k,
            mesh: world::World::default().mesh(k),
            water: None,
            bytes: 0,
        };
        c.pending.push_back(upload());
        c.plan(k, 12, true, default(), &empty);
        assert!(!c.queue.contains(&k));
        c.plan(k, 12, true, default(), &HashSet::from([k]));
        assert!(c.pending.is_empty());
        assert_eq!(c.queue.pop(), Some(k));
        c.pending.push_back(upload());
        c.plan(IVec2::new(12, 0), 12, true, default(), &empty);
        assert!(c.pending.is_empty() && c.distant.contains(&k) && c.queue.contains(&k));
    }
    #[test]
    fn camera_counter_ignores_non_terrain_and_offscreen_copies() {
        let mut world = bevy::prelude::World::new();
        let [shown, hidden, other] = std::array::from_fn(|_| world.spawn_empty().id());
        let mut cache = ChunkEntities::default();
        cache.instances.insert((IVec2::ZERO, IVec2::ZERO), shown);
        cache.instances.insert((IVec2::ZERO, IVec2::X * 32), hidden);
        let mut visible = bevy::camera::visibility::VisibleEntities::default();
        visible
            .get_mut(std::any::TypeId::of::<Mesh3d>())
            .extend([shown, other]);
        assert_eq!(cache.in_camera(&visible), (1, 2));
    }
    #[test]
    fn circular_view_keeps_every_cell_in_reach_at_seams() {
        for radius in [16, 19, 101, world::MAX_RADIUS] {
            let settings = world::Settings { radius, wrap: true };
            let mut cache = ChunkEntities::default();
            let eye = IVec3::new(radius - 1, 0, -radius);
            let center = world::chunk_of(eye);
            cache.plan(center, 5, true, settings, &HashSet::new());
            for x in -80..=80 {
                for z in -80..=80 {
                    if x * x + z * z > 80 * 80 {
                        continue;
                    }
                    let raw = eye + IVec3::new(x, 0, z);
                    let p = settings.canonical(raw).unwrap();
                    assert!(
                        cache
                            .visible
                            .contains(&(world::chunk_of(p), (raw - p).xz()))
                    );
                }
            }
        }
    }
    #[test]
    fn far_corners_are_skipped_and_wrap_reuses_instances() {
        let s = world::Settings {
            radius: world::MAX_RADIUS,
            wrap: true,
        };
        let mut c = ChunkEntities::default();
        let a = IVec2::new(4095, -4096);
        let b = IVec2::new(-4096, 4095);
        c.plan(a, 24, true, s, &HashSet::new());
        let old = c.visible.clone();
        assert!(old.len() < 2100);
        let shift = loop_shift(a, b, s);
        assert_eq!(shift, IVec2::new(-131072, 131072));
        c.plan(b, 24, true, s, &HashSet::new());
        assert!(
            old.iter()
                .filter(|(k, o)| c.visible.contains(&(*k, *o + shift)))
                .count()
                > old.len() * 9 / 10
        );
    }
    #[test]
    fn detail_follows_the_nearest_copy_with_hysteresis() {
        let mut c = ChunkEntities::default();
        let k = IVec2::new(8, 0);
        for (x, far) in [(0, true), (2, true), (5, false), (2, false), (0, true)] {
            c.plan(IVec2::new(x, 0), 12, true, default(), &HashSet::new());
            assert_eq!(c.distant.contains(&k), far);
        }
        let mut small = ChunkEntities::default();
        small.plan(
            IVec2::ZERO,
            12,
            true,
            world::Settings {
                radius: 19,
                wrap: true,
            },
            &HashSet::new(),
        );
        assert!(small.distant.is_empty());
    }
    #[test]
    fn edited_mesh_is_requeued_once_and_old_task_is_discarded() {
        let mut cache = ChunkEntities::default();
        let k = IVec2::ZERO;
        let settings = world::Settings {
            radius: 16,
            wrap: true,
        };
        cache.plan(k, 4, true, settings, &HashSet::new());
        assert_eq!(cache.queue.len(), 4);
        for &key in cache.copies.keys() {
            cache.meshes.insert(key, default());
        }
        assert!(cache.ready());
        let pool = bevy::tasks::TaskPoolBuilder::new().num_threads(1).build();
        cache.running.insert(
            k,
            pool.spawn(async { (world::World::default().mesh(IVec2::ZERO), None) }),
        );
        cache.plan(k, 4, true, settings, &HashSet::from([k]));
        assert!(cache.running.is_empty());
        assert_eq!(cache.queue, vec![k]);
        assert!(cache.meshes.contains_key(&k));
        assert_eq!(cache.progress(), (3, 4));
        cache.plan(k, 4, true, settings, &HashSet::from([k, IVec2::splat(900)]));
        assert_eq!(cache.queue, vec![k]);
        cache.plan(IVec2::ONE, 2, true, settings, &HashSet::new());
        assert_eq!(cache.queue, vec![k]);
    }
}
