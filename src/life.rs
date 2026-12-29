use crate::{
    avatar,
    game::{Session, Stats},
    player::Player,
    world::{Block, World},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const GROW: f32 = 45.;
const LIMIT: usize = 256;
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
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
                    && world.settings.canonical(p) == Some(p)
                    && world.editable(p)
                    && seen.insert(p)
                    && world.block(p) == Some(Block::Tuft)
                    && matches!(world.block(p - IVec3::Y), Some(Block::Grass | Block::Dirt))
            })
    }
    fn growth_rate(&self) -> f32 {
        1. + self.rank(crate::game::Discipline::Farm) as f32 * 0.03
    }
    pub fn remaining(&self, p: IVec3) -> Option<u8> {
        self.crops
            .iter()
            .find(|c| c.pos == p.to_array())
            .map(|c| ((GROW - c.age) / self.growth_rate()).ceil() as u8)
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
        let Some(seconds) = self.remaining(p) else {
            return Err("crop.missing");
        };
        let mut pack = self.pack;
        if pack.insert(Block::Tuft, if seconds == 0 { 3 } else { 1 }) != 0 {
            return Err("crop.space");
        }
        self.pack = pack;
        self.uproot(p);
        Ok(seconds == 0)
    }
}
impl Session {
    pub(crate) fn hit_spirit(&mut self, damage: u8) {
        if self.encounter.hp == 0 {
            return;
        }
        if self.encounter.hurt(damage) {
            let xp = self.stats.practice(crate::game::Discipline::Combat, 30);
            self.reward(xp, "reward.spirit");
        } else if self.encounter.target.is_some() {
            self.encounter.target = Some(self.encounter.hp);
        }
    }
    pub fn reward(&mut self, amount: u32, what: &'static str) {
        let level = self.stats.gain(amount).then(|| self.stats.level());
        self.notify(crate::i18n::Message::Reward {
            amount,
            what,
            level,
        });
    }
}
#[derive(Default)]
pub struct Encounter {
    pub target: Option<u8>,
    pub(crate) pos: Vec3,
    pub(crate) hp: u8,
    spawn: f32,
    attack: f32,
    pub strike: Option<Strike>,
    pub magic: crate::magic::Magic,
}
/// Fixed timing per swing: the render pose and hit window share the same phase.
#[derive(Clone, Copy)]
pub struct Strike {
    pub blade: Option<usize>,
    pub phase: f32,
    duration: f32,
    resolved: bool,
    landed: bool,
}
impl Strike {
    pub const CONTACT: f32 = 0.4;
    fn new(blade: Option<usize>, stats: &Stats) -> Self {
        let seconds = match blade {
            Some(3) => 0.48,
            Some(4) => 0.29,
            _ => 0.4,
        };
        let haste = stats.attribute(1) * 2 + stats.rank(crate::game::Discipline::Combat);
        Self {
            blade,
            phase: 0.,
            duration: seconds / (1. + haste as f32 / 100.),
            resolved: false,
            landed: false,
        }
    }
}
pub const WISP_HP: u8 = 12;
impl Encounter {
    pub fn fresh() -> Self {
        Self {
            spawn: 30.,
            ..default()
        }
    }
    fn relative(&self, world: &World, eye: Vec3) -> Vec3 {
        let mut d = self.pos - eye;
        world.settings.cross(&mut d);
        d
    }
    fn hurt(&mut self, damage: u8) -> bool {
        if self.hp == 0 {
            return false;
        }
        self.hp = self.hp.saturating_sub(damage);
        if self.hp == 0 {
            self.spawn = 30.;
            self.target = None;
            true
        } else {
            false
        }
    }
}
pub(crate) fn clear(world: &World, eye: Vec3, d: Vec3) -> bool {
    let n = (d.length() * 4.).ceil().max(1.) as i32;
    (1..=n).all(|i| !world.solid((eye + d * (i as f32 / n as f32)).floor().as_ivec3()))
}
// One roaming spirit per encounter, never active while paused or in creative mode.
pub fn tick(
    mut s: ResMut<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    time: Res<Time>,
) {
    if s.stats.creative {
        return;
    }
    let dt = time.delta_secs();
    s.tick_magic(&world, dt);
    let growth = s.stats.growth_rate();
    for c in &mut s.stats.crops {
        c.age = (c.age + dt * growth).min(GROW);
    }
    let eye = camera.translation;
    let e = &mut s.encounter;
    if let Some(strike) = &mut e.strike {
        strike.phase = (strike.phase + dt / strike.duration).min(1.);
        if strike.phase >= 1. && strike.resolved {
            e.strike = None;
        }
    }
    e.attack -= dt;
    e.target = None;
    if e.hp == 0 {
        e.spawn -= dt;
        if e.spawn <= 0. {
            e.spawn = 4.;
            let forward = (*camera.forward() * Vec3::new(1., 0., 1.)).normalize_or_zero();
            for i in [0., 1., -1., 2., -2., 3.] {
                let offset = Quat::from_rotation_y(i) * forward * 10. - Vec3::Y * 0.35;
                let mut pos = eye + offset;
                world.settings.cross(&mut pos);
                if world.editable(pos.floor().as_ivec3()) && clear(&world, eye, offset) {
                    e.pos = pos;
                    e.hp = WISP_HP;
                    e.attack = 2.;
                    break;
                }
            }
        }
        return;
    }
    let d = e.relative(&world, eye);
    let dist = d.length();
    if dist > 28. || world.solid(e.pos.floor().as_ivec3()) {
        e.hp = 0;
        e.spawn = 10.;
        return;
    }
    let dest = -d - Vec3::Y * 0.35;
    if dist > 1.45 {
        let step = dest.normalize_or_zero() * dt.min(0.1) * 1.25;
        if !world.solid((e.pos + step).floor().as_ivec3()) {
            e.pos += step;
            world.settings.cross(&mut e.pos);
        }
    } else if e.attack <= 0. && clear(&world, eye, d) {
        e.attack = 2.5;
        if e.magic.ward > 0. {
            e.magic.ward = 0.;
            s.notify("magic.blocked");
            return;
        }
        s.stats.take_damage(2);
        s.notify("reward.attack");
    }
}
pub fn interact(
    s: &mut Session,
    world: &World,
    camera: &Transform,
    mouse: &ButtonInput<MouseButton>,
) -> bool {
    let e = &mut s.encounter;
    let blade = [3, 4].into_iter().find(|&i| s.stats.uses(i) > 0);
    if e.strike.is_some_and(|a| a.blade != blade) {
        e.strike = None;
    }
    let contact = e.strike.as_mut().is_some_and(|a| {
        let hit = !a.resolved && a.phase >= Strike::CONTACT;
        a.resolved |= hit;
        hit
    });
    if e.hp == 0 {
        return false;
    }
    let eye = camera.translation;
    let mut d = e.relative(world, eye);
    // Movement runs after the chase. Keep the camera outside the model even
    // when the player sprints straight into it.
    if d.length_squared() < 1.0 {
        let away = d.try_normalize().unwrap_or(*camera.forward());
        if !clear(world, eye, away) || !world.editable((eye + away).floor().as_ivec3()) {
            // Losing the target against a wall is not a player respawn.
            *e = Encounter {
                magic: std::mem::take(&mut e.magic),
                ..Encounter::fresh()
            };
            return false;
        }
        e.pos = eye + away;
        world.settings.cross(&mut e.pos);
        d = away;
    }
    let t = d.dot(*camera.forward());
    if !(0.0..=3.5).contains(&t)
        || (d - *camera.forward() * t).length_squared() > 0.33
        || !clear(world, eye, d)
    {
        return false;
    }
    e.target = Some(e.hp);
    if mouse.pressed(MouseButton::Left) && e.strike.is_none() {
        e.strike = Some(Strike::new(blade, &s.stats));
    }
    if contact {
        if let Some(strike) = &mut e.strike {
            strike.landed = true;
        }
        let damage = match blade {
            Some(3) => 6,
            Some(_) => 4,
            None => 2,
        } + s.stats.attribute(0) as u8
            + u8::from(s.stats.training.talent == Some(2));
        if let Some(i) = blade {
            s.stats.wear(i);
        }

        s.hit_spirit(damage);
    }
    true
}

#[derive(Resource)]
pub struct Art {
    spirit: Handle<Mesh>,
    ears: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}
pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Art {
        spirit: meshes.add(avatar::wisp()),
        ears: meshes.add(avatar::ears()),
        material: materials.add(StandardMaterial {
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
    mut existing: Query<(Entity, &mut Transform, &mut Mesh3d), VisibleModels>,
) {
    let eye = camera.translation;
    let mut iter = existing.iter_mut();
    let mut show = |tf: Transform, mesh: &Handle<Mesh>| {
        if let Some((_, mut tr, mut model)) = iter.next() {
            tr.set_if_neq(tf);
            if model.0 != *mesh {
                model.0 = mesh.clone();
            }
        } else {
            commands.spawn((
                Visual,
                tf,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(art.material.clone()),
            ));
        }
    };
    if !s.menu {
        let e = &s.encounter;
        if e.hp > 0 {
            let d = e.relative(&world, eye);
            let mut tf = Transform::from_translation(eye + d);
            tf.rotation = Quat::from_rotation_y((-d.x).atan2(-d.z));
            if e.strike.is_some_and(|a| a.landed && a.phase < 0.72) {
                tf.scale = Vec3::splat(0.84);
            }
            show(tf, &art.spirit);
        }
        for crop in &s.stats.crops {
            let mut d = IVec3::from_array(crop.pos).as_vec3() + Vec3::new(0.5, 0., 0.5) - eye;
            world.settings.cross(&mut d);
            if crop.age >= GROW && d.length_squared() < 48. * 48. {
                show(Transform::from_translation(eye + d), &art.ears);
            }
        }
    }
    for (entity, _, _) in iter {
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
    #[test]
    fn spirit_moves_out_of_camera_without_awarding_xp() {
        let mut s = Session::default();
        let world = World::generate(42, default());
        let camera = Transform::from_xyz(0.5, 60.5, 2.5);
        s.encounter.hp = 12;
        s.encounter.pos = camera.translation;
        assert!(interact(&mut s, &world, &camera, &default()));
        assert_eq!(s.encounter.pos.distance(camera.translation), 1.);
        assert_eq!(s.stats.xp, 0);
    }
    #[test]
    fn spirit_requires_line_of_sight_and_rewards_once() {
        let mut s = Session::default();
        s.stats.xp = 80;
        let mut w = World::generate(42, default());
        let camera = Transform::from_xyz(0.5, 60.5, 2.5);
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        s.encounter.hp = 4;
        s.encounter.pos = Vec3::new(0.5, 60.5, 0.5);
        let wall = IVec3::new(0, 60, 1);
        w.set(wall, Some(Block::Stone));
        assert!(!interact(&mut s, &w, &camera, &mouse));
        w.set(wall, None);
        assert!(interact(&mut s, &w, &camera, &mouse));
        assert_eq!(s.stats.xp, 80);
        assert_eq!(s.encounter.hp, 4);
        s.encounter.strike.as_mut().unwrap().phase = Strike::CONTACT;
        assert!(interact(&mut s, &w, &camera, &mouse));
        assert!(interact(&mut s, &w, &camera, &mouse));
        assert_eq!(s.encounter.hp, 2);
        s.encounter.strike = None;
        assert!(interact(&mut s, &w, &camera, &mouse));
        s.encounter.strike.as_mut().unwrap().phase = 0.95;
        assert!(interact(&mut s, &w, &camera, &mouse));
        assert!(!interact(&mut s, &w, &camera, &mouse));
        assert_eq!(s.stats.xp, 110);
        assert_eq!(s.stats.level(), 2);
    }
}
