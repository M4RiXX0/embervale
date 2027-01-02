use crate::{
    avatar,
    game::{Session, Stats},
    lighting::SolarTime,
    player::Player,
    world::{Block, World},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

mod wildlife;
pub(crate) use wildlife::{Pose, Species};

const GROW: f32 = 45.;
const LIMIT: usize = 256;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crop {
    pos: [i32; 3],
    age: f32,
}
impl Stats {
    pub fn valid_crops(&self, world: &World) -> bool {
        let mut seen = std::collections::HashSet::new();
        self.crops.len() <= LIMIT
            && self.crops.iter().all(|c| {
                let p = IVec3::from_array(c.pos);
                (0.0..=GROW).contains(&c.age)
                    && world.settings.editable_cell(p) == Some(p)
                    && seen.insert(p)
                    && world.block(p) == Some(Block::Tuft)
                    && matches!(world.block(p - IVec3::Y), Some(Block::Grass | Block::Dirt))
            })
    }
    fn growth_rate(&self, sun: &SolarTime) -> f32 {
        sun.plant_growth() * (1. + self.rank(crate::game::Discipline::Farm) as f32 * 0.03)
    }
    pub fn crop(&self, p: IVec3) -> Option<&Crop> {
        self.crops.iter().find(|c| c.pos == p.to_array())
    }
    pub fn remaining(&self, p: IVec3, sun: &SolarTime) -> Option<u8> {
        let crop = self.crop(p)?;
        Some(((GROW - crop.age) / self.growth_rate(sun)).ceil() as u8)
    }
    pub fn plant(&mut self, world: &mut World, pos: IVec3) -> Result<(), &'static str> {
        let Some(p) = world.settings.canonical(pos) else {
            return Err("crop.boundary");
        };
        if !world.editable(p)
            || world.submerged(p.as_vec3())
            || world.block(p).is_some()
            || !matches!(world.block(p - IVec3::Y), Some(Block::Grass | Block::Dirt))
        {
            return Err("crop.ground");
        }
        if self.crops.len() >= LIMIT {
            return Err("crop.limit");
        }
        if self.at(self.selected) != Some(Block::Tuft) {
            return Err("crop.select");
        }
        self.pack.remove(self.selected, 1);
        self.crops.push(Crop {
            pos: p.to_array(),
            age: 0.,
        });
        world.set(p, Some(Block::Tuft));
        Ok(())
    }
    pub fn uproot(&mut self, p: IVec3) {
        self.crops.retain(|c| c.pos != p.to_array());
    }
    pub fn harvest(&mut self, p: IVec3) -> Result<bool, &'static str> {
        let Some(crop) = self.crop(p) else {
            return Err("crop.missing");
        };
        let ready = crop.age >= GROW;
        let mut pack = self.pack;
        if pack.insert(Block::Tuft, if ready { 3 } else { 1 }) != 0 {
            return Err("crop.space");
        }
        self.pack = pack;
        self.uproot(p);
        Ok(ready)
    }
}
impl Session {
    pub fn reward(&mut self, amount: u32, what: &'static str) {
        let level = self.stats.gain(amount).then(|| self.stats.level());
        self.notify(crate::i18n::Message::Reward {
            amount,
            what,
            level,
        });
    }
}
#[derive(Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct Encounter {
    wildlife: wildlife::Wildlife,
    pub strike: Option<Strike>,
    pub magic: crate::magic::Magic,
}
impl Encounter {
    pub(crate) fn valid_replica(&self, settings: crate::world::Settings) -> bool {
        self.wildlife.valid_replica(settings)
            && self.magic.valid_replica()
            && self.strike.is_none_or(|a| {
                (0.0..=1.).contains(&a.phase)
                    && a.weapon.is_none_or(|(i, _)| i < crate::game::tool_count())
            })
    }
    pub(crate) fn exchange_population(&mut self, other: &mut Self) {
        std::mem::swap(&mut self.wildlife, &mut other.wildlife);
    }
}
/// Fixed timing per swing: the render pose and hit window share the same phase.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Strike {
    pub weapon: Option<(usize, bool)>,
    pub phase: f32,
    attack: crate::game::Attack,
    resolved: bool,
}
impl Strike {
    pub const CONTACT: f32 = 0.4;
    pub(crate) fn new(weapon: Option<(usize, bool)>, stats: &Stats) -> Self {
        Self {
            weapon,
            phase: 0.,
            attack: stats.attack(weapon),
            resolved: false,
        }
    }
}
pub(crate) fn clear(world: &World, eye: Vec3, d: Vec3) -> bool {
    !world.obstructed(eye, d)
}
fn in_hollow(world: &World, pos: Vec3) -> bool {
    let p = pos.floor().as_ivec3();
    world
        .habitat(p.xz())
        .is_some_and(|(h, b)| b == crate::world::Biome::Hollow && (1..=6).contains(&(p.y - h)))
        && world.solid_at(pos).is_none()
}
/// World systems run exactly once, regardless of the number of pawns.
pub fn population(
    nearby: Res<crate::game::server::Nearby>,
    sun: Res<SolarTime>,
    mut s: ResMut<Session>,
    world: Res<World>,
    camera: Single<(&Transform, &Player)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    let (camera, player) = *camera;
    let seed = s.stats.seed;
    let owner = s.present();
    let observers = &nearby.0[..];
    s.encounter.wildlife.warning = None;
    if !s.stats.creative {
        let growth = s.stats.growth_rate(&sun);
        for c in &mut s.stats.crops {
            c.age = (c.age + dt * growth).min(GROW);
        }
    }
    // A spectator at a respawn point cannot attract animals. With no
    // observers the population sleeps, while crops and world time continue.
    let (eye, quiet, rest) = if owner {
        (camera, player.crouched, observers)
    } else if let Some((first, rest)) = observers.split_first() {
        (&first.tf, first.quiet, rest)
    } else {
        return;
    };
    if !s.stats.creative && s.encounter.wildlife.ready_to_step(dt) {
        s.encounter.wildlife.warning =
            s.encounter
                .wildlife
                .challenge_group(&world, eye.translation, quiet, rest);
    }
    s.encounter
        .wildlife
        .tick_group(&world, seed, eye, quiet, dt, rest);
}
pub fn tick(
    mut s: ResMut<Session>,
    world: Res<World>,
    camera: Single<(&Transform, &Player)>,
    time: Res<Time>,
) {
    let (camera, player) = *camera;
    let dt = time.delta_secs();
    let e = &mut s.encounter;
    if let Some(strike) = &mut e.strike {
        strike.phase = (strike.phase + dt / strike.attack.seconds).min(1.);
        if strike.phase >= 1. && strike.resolved {
            e.strike = None;
        }
    }
    if s.stats.creative {
        return;
    }
    // Every pawn sees the same pre-movement positions for this frame.
    if let Some((eye, message)) = s.encounter.wildlife.warning
        && eye == camera.translation
    {
        s.notify(message);
    }
    let hp = s.stats.hp;
    s.stats.metabolism(dt);
    s.damage += hp.saturating_sub(s.stats.hp);
    s.tick_magic(&world, dt);
    if s.returning == 0.
        && let Some(damage) =
            s.encounter
                .wildlife
                .contact(&world, camera.translation, player.lowering())
    {
        s.charge_hit(damage);
    }
}

impl Session {
    pub(crate) fn charge_hit(&mut self, damage: u8) {
        if self.encounter.magic.ward > 0. {
            self.encounter.magic.ward = 0.;
            self.notify("magic.blocked");
        } else {
            self.hit(damage);
            self.notify("reward.attack");
        }
    }
}

pub fn interact(
    s: &mut Session,
    world: &World,
    camera: &Transform,
    mouse: &ButtonInput<MouseButton>,
) -> bool {
    let e = &mut s.encounter;
    let weapon = s.stats.held().map(|(i, c)| (i, c.basic));
    if e.strike.is_some_and(|a| a.weapon != weapon) {
        e.strike = None;
    }
    let contact = e.strike.as_mut().and_then(|a| {
        // Do not defer an exact contact frame due to accumulated f32 error.
        let hit = !a.resolved && a.phase + f32::EPSILON >= Strike::CONTACT;
        a.resolved |= hit;
        hit.then_some(a.attack.damage)
    });
    let eye = camera.translation;
    let Some(hit) = e.animal_target(world, eye, *camera.forward(), 3.5) else {
        return false;
    };
    if mouse.pressed(MouseButton::Left) && e.strike.is_none() {
        e.strike = Some(Strike::new(weapon, &s.stats));
    }
    if let Some(damage) = contact {
        if !s.hit_animal(world, hit, damage) {
            return true;
        }
        if let Some((i, _)) = weapon {
            s.stats.wear(i);
        }
    }
    true
}

#[derive(Resource)]
pub struct Art {
    firefly: Handle<Mesh>,
    glow: Handle<StandardMaterial>,
    hurt: Handle<StandardMaterial>,
    ears: Handle<Mesh>,
    animals: [Vec<Handle<Mesh>>; Species::ALL.len()],
    coats: [Handle<StandardMaterial>; Species::ALL.len()],
    vertex_color: Handle<StandardMaterial>,
}
pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let coats = Species::ALL.map(|species| {
        materials.add(StandardMaterial {
            base_color_texture: Some(images.add(crate::textures::coat_image(species))),
            unlit: true,
            ..default()
        })
    });
    commands.insert_resource(Art {
        firefly: meshes.add(avatar::firefly()),
        hurt: materials.add(StandardMaterial {
            base_color: Color::srgb(1., 0.35, 0.32),
            unlit: true,
            ..default()
        }),
        glow: materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(3.2, 2.4, 0.12),
            unlit: true,
            ..default()
        }),
        ears: meshes.add(avatar::ears()),
        animals: Species::ALL.map(|species| {
            Pose::sequence(species)
                .map(|pose| meshes.add(avatar::animal(species, pose)))
                .collect()
        }),
        coats,
        vertex_color: materials.add(StandardMaterial {
            unlit: true,
            ..default()
        }),
    });
}
#[derive(Component)]
pub struct Visual;
type VisibleModels = (With<Visual>, Without<Player>);
pub fn display(
    mut commands: Commands,
    art: Res<Art>,
    s: Res<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    mut existing: Query<
        (
            Entity,
            &mut Transform,
            &mut Mesh3d,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        VisibleModels,
    >,
) {
    let eye = camera.translation;
    let mut iter = existing.iter_mut();
    let mut show = |tf: Transform, mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>| {
        if let Some((id, mut tr, mut model, mut paint)) = iter.next() {
            if paint.0 != *material {
                paint.0 = material.clone();
            }
            tr.set_if_neq(tf);
            if model.0 != *mesh {
                model.0 = mesh.clone();
                commands
                    .entity(id)
                    .remove::<bevy::camera::primitives::Aabb>();
            }
        } else {
            commands.spawn((
                Visual,
                tf,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
            ));
        }
    };
    if !s.menu {
        let e = &s.encounter;
        if in_hollow(&world, eye) {
            for tf in e.wildlife.lights(eye) {
                show(tf, &art.firefly, &art.glow);
            }
        }
        for (index, (species, tf, frame)) in e.wildlife.poses(&world, eye).enumerate() {
            let material = if e.wildlife.flashing(index) {
                &art.hurt
            } else {
                &art.coats[species as usize]
            };
            show(tf, &art.animals[species as usize][frame.index()], material);
        }
        for crop in &s.stats.crops {
            let d = world.settings.delta(
                eye,
                IVec3::from_array(crop.pos).as_vec3() + Vec3::new(0.5, 0., 0.5),
            );
            if crop.age >= GROW && d.length_squared() < 48. * 48. {
                show(
                    Transform::from_translation(eye + d),
                    &art.ears,
                    &art.vertex_color,
                );
            }
        }
    }
    for (entity, ..) in iter {
        commands.entity(entity).despawn();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planting_and_early_collection_cannot_farm_xp() {
        let mut world = World::generate(123, default());
        let p = IVec3::new(1, 60, 1);
        world.set(p - IVec3::Y, Some(Block::Dirt));
        let mut stats = Stats::default();
        stats.pack.insert(Block::Tuft, 1);
        stats.plant(&mut world, p).unwrap();
        assert!(stats.valid_crops(&world));
        for (i, expected) in [45, 38, 50, 75].into_iter().enumerate() {
            assert_eq!(
                stats.remaining(p, &SolarTime::mid_season(i)),
                Some(expected)
            );
        }
        assert_eq!(stats.harvest(p), Ok(false));
        assert_eq!(stats.xp, 0);
        assert_eq!(stats.pack.count(Block::Tuft), 1);
        world.set(p, None);
        stats.plant(&mut world, p).unwrap();
        stats.crops[0].age = GROW;
        let mut loaded: Stats = ron::from_str(&ron::to_string(&stats).unwrap()).unwrap();
        assert!(loaded.valid_crops(&world));
        assert_eq!(loaded.harvest(p), Ok(true));
        assert!(loaded.harvest(p).is_err());
        assert_eq!(loaded.pack.count(Block::Tuft), 3);
        world.set(p - IVec3::Y, None);
        assert!(!stats.valid_crops(&world));
    }
}

#[test]
fn fireflies_only_appear_in_open_hollows() {
    let w = World::generate(0, default());
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs_f32(0.1));
    let spawn = w.spawn();
    let eye = (-300..300)
        .step_by(2)
        .find_map(|x| {
            (-300..300).step_by(2).find_map(|z| {
                let q = IVec2::new(x, z);
                let (h, b) = w.habitat(q)?;
                if b != crate::world::Biome::Hollow {
                    return None;
                }
                let eye = Vec3::new(x as f32 + 0.5, h as f32 + 2.55, z as f32 + 0.5);
                let d = Vec3::new(0., -0.35, -10.);
                (in_hollow(&w, eye)
                    && in_hollow(&w, eye + d)
                    && clear(&w, eye, d)
                    && [-4, 0, 4]
                        .into_iter()
                        .all(|i| in_hollow(&w, eye + d * 0.5 + Vec3::X * i as f32)))
                .then_some(eye)
            })
        })
        .unwrap();

    app.insert_resource(w)
        .insert_resource(time)
        .init_resource::<Session>()
        .init_resource::<SolarTime>()
        .init_resource::<crate::game::server::Nearby>()
        .add_systems(Update, (population, tick).chain());
    let id = app
        .world_mut()
        .spawn((Player::default(), Transform::from_translation(spawn)))
        .id();
    for _ in 0..50 {
        app.update();
    }

    assert!(
        app.world()
            .resource::<Session>()
            .encounter
            .wildlife
            .lights(spawn)
            .next()
            .is_none()
    );
    app.world_mut()
        .get_mut::<Transform>(id)
        .unwrap()
        .translation = eye;
    app.update();
    let encounter = &app.world().resource::<Session>().encounter;

    assert!(encounter.wildlife.lights(eye).next().is_some());
    assert!(
        encounter
            .wildlife
            .lights(eye)
            .all(|tf| in_hollow(app.world().resource::<World>(), tf.translation))
    );
    app.world_mut()
        .get_mut::<Transform>(id)
        .unwrap()
        .translation = spawn;
    app.update();

    assert!(
        app.world()
            .resource::<Session>()
            .encounter
            .wildlife
            .lights(spawn)
            .next()
            .is_none()
    );
}
