//! Local, transient wildlife. Terrain queries run on a fixed tick. Rendering
//! interpolates between reserved foot positions with the shortest wrapped delta.
use super::*;
mod hunting;
mod navigation;
mod pursuit;
use crate::world::{Biome, hash};
use navigation::{occupied_cell, step_to};
use std::sync::OnceLock;

// A full shoal must not displace all nearby woodland animals (or vice versa).
const LAND_LIMIT: usize = 12;
const WATER_LIMIT: usize = 10;
const LIMIT: usize = LAND_LIMIT + WATER_LIMIT;
const STEP: f32 = 0.1;
const WINDUP_TICKS: u8 = 5;
const RUSH_TICKS: u8 = 15;
const DIRECTIONS: [IVec2; 8] = [
    IVec2::Y,
    IVec2::ONE,
    IVec2::X,
    IVec2::new(1, -1),
    IVec2::NEG_Y,
    IVec2::NEG_ONE,
    IVec2::NEG_X,
    IVec2::new(-1, 1),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize, serde::Serialize)]
pub(crate) enum Species {
    Fox,
    Boar,
    Wolf,
    Bear,
    Hare,
    Chamois,
    Deer,
    Perch,
    Herring,
    Pheasant,
}
/// Baked poses are shared by all individuals. A single pose also defines
/// the head position for targeting, including transitions into a grazing pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pose {
    Step(usize),
    Graze(usize),
    Flutter(usize),
    Charge(usize),
}
impl Pose {
    const STRIDE: usize = 12;
    const BEND: usize = 4;
    pub(crate) fn sequence(s: Species) -> impl Iterator<Item = Self> {
        (0..Self::STRIDE)
            .map(Self::Step)
            .chain(
                (0..=Self::BEND)
                    .filter(move |_| !s.swims())
                    .map(Self::Graze),
            )
            .chain(
                (0..Self::STRIDE)
                    .filter(move |_| s == Species::Pheasant)
                    .map(Self::Flutter),
            )
            .chain(
                (0..Self::STRIDE)
                    .filter(move |_| s.can_charge())
                    .map(Self::Charge),
            )
    }
    pub(super) fn index(self) -> usize {
        match self {
            Self::Step(n) => n,
            Self::Graze(n) => Self::STRIDE + n,
            Self::Charge(n) | Self::Flutter(n) => Self::STRIDE + Self::BEND + 1 + n,
        }
    }
    pub(crate) fn phase(self) -> f32 {
        match self {
            Self::Step(n) | Self::Flutter(n) | Self::Charge(n) => {
                n as f32 * std::f32::consts::TAU / Self::STRIDE as f32
            }
            Self::Graze(_) => 0.,
        }
    }
    pub(crate) fn bend(self) -> f32 {
        match self {
            Self::Charge(_) => 0.75,
            Self::Graze(n) => n as f32 / Self::BEND as f32,
            _ => 0.,
        }
    }
}

/// Dimensions used by both the baked land animal meshes and their targeting boxes.
pub(crate) struct Body {
    pub width: f32,
    pub length: f32,
    pub belly: f32,
    pub depth: f32,
    pub head: f32,
    pub face: Vec3,
    pub shoulder: Vec3,
}

impl Species {
    pub const ALL: [Self; 10] = [
        Self::Fox,
        Self::Boar,
        Self::Wolf,
        Self::Bear,
        Self::Hare,
        Self::Chamois,
        Self::Deer,
        Self::Perch,
        Self::Herring,
        Self::Pheasant,
    ];
    fn stride_length(self) -> f32 {
        match self {
            Self::Bear => 1.48,
            Self::Wolf | Self::Deer => 1.22,
            Self::Chamois => 1.09,
            Self::Fox => 0.88,
            Self::Pheasant => 0.74,
            Self::Herring | Self::Perch => 0.80,
            _ => 1.,
        }
    }

    fn can_charge(self) -> bool {
        matches!(self, Self::Boar | Self::Chamois | Self::Wolf | Self::Bear)
    }

    fn predator(self) -> bool {
        matches!(self, Self::Wolf | Self::Bear)
    }

    pub fn swims(self) -> bool {
        matches!(self, Self::Perch | Self::Herring)
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Fox => "mob.fox",
            Self::Boar => "mob.boar",
            Self::Wolf => "mob.wolf",
            Self::Bear => "mob.bear",
            Self::Hare => "mob.hare",
            Self::Chamois => "mob.chamois",
            Self::Deer => "mob.deer",
            Self::Perch => "mob.perch",
            Self::Herring => "mob.herring",
            Self::Pheasant => "mob.pheasant",
        }
    }
    pub(crate) fn body(self, pose: Pose) -> Option<Body> {
        let (width, length, belly, depth, head, neck) = match self {
            Self::Fox => (0.31, 0.68, 0.25, 0.30, 0.31, 0.13),
            Self::Wolf => (0.40, 0.86, 0.39, 0.38, 0.34, 0.19),
            Self::Bear => (0.77, 1.30, 0.345, 0.82, 0.50, 0.16),
            Self::Boar => (0.55, 0.94, 0.24, 0.54, 0.40, -0.02),
            Self::Pheasant => (0.25, 0.39, 0.17, 0.25, 0.17, 0.21),
            Self::Hare => (0.23, 0.36, 0.10, 0.23, 0.21, 0.13),
            Self::Deer => (0.43, 0.90, 0.58, 0.45, 0.32, 0.41),
            Self::Chamois => (0.45, 0.81, 0.44, 0.45, 0.31, 0.41),
            Self::Perch | Self::Herring => return None,
        };
        let bend = pose.bend();
        let upright = belly + depth * 0.5 + neck;
        let front = length * 0.5 + head * 0.33;
        // A rooting boar tucks its jaw into its chest. Short-necked animals
        // never grow an exposed segment between the shoulders and skull.
        let mut shoulder = Vec3::new(0., belly + depth * 0.5, length * 0.35);
        let (y, z) = match self {
            Self::Deer | Self::Chamois => {
                // Rotate a fixed-length neck. Lower the pivot inside the chest
                // just enough for the nose to reach the grass.
                let reach = front - shoulder.z;
                let angle = neck.atan2(reach) * (1. - 2. * bend);
                let radius = neck.hypot(reach);
                shoulder.y -= (shoulder.y - neck - head * 0.73) * bend;
                (
                    shoulder.y + radius * angle.sin(),
                    shoulder.z + radius * angle.cos(),
                )
            }
            Self::Wolf => (upright - 0.31 * bend, front + 0.07 + 0.04 * bend),
            Self::Bear => (upright - 0.22 * bend, front + 0.045 * bend),
            Self::Boar => (upright - 0.205 * bend, front - 0.045 * bend * bend),
            Self::Fox | Self::Hare => (upright.lerp(head * 0.73, bend), front + 0.025 * bend),
            _ => (upright.lerp(head * 0.73, bend), front + 0.14 * bend),
        };
        Some(Body {
            width,
            length,
            belly,
            depth,
            head,
            face: Vec3::new(0., y, z),
            shoulder,
        })
    }

    fn profile(self) -> &'static Profile {
        &profiles()[self as usize]
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Hunt {
    range: f32,
    windup: u8,
    recovery: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    species: Species,
    hp: u8,
    #[serde(default)]
    damage: u8,
    combat_xp: u8,
    #[serde(default)]
    charge_speed: f32,
    hunt: Option<Hunt>,
    loot: Vec<(Block, u8)>,
    speed: f32,
    alert: f32,
    group: u8,
    habitats: Vec<(Biome, u8)>,
}
impl Profile {
    fn weight(&self, b: Biome) -> u32 {
        self.habitats
            .iter()
            .find(|h| h.0 == b)
            .map_or(0, |h| h.1.into())
    }
    fn valid(&self) -> bool {
        self.hp > 0
            && (1..=100).contains(&self.combat_xp)
            && if self.species.can_charge() {
                (1..=10).contains(&self.damage) && (self.speed..=6.).contains(&self.charge_speed)
            } else {
                self.damage == 0 && self.charge_speed == 0.
            }
            && match &self.hunt {
                Some(hunt) => {
                    self.species.predator()
                        && (1.4..=self.alert.min(4.)).contains(&hunt.range)
                        && (3..=15).contains(&hunt.windup)
                        && (5..=60).contains(&hunt.recovery)
                }
                None => !self.species.predator(),
            }
            && !self.loot.is_empty()
            && self.loot.iter().enumerate().all(|(i, &(item, count))| {
                (1..=crate::pack::LIMIT).contains(&count)
                    && (crate::game::camp::cookable(item).is_some()
                        || item.leather()
                        || matches!(
                            item,
                            Block::Bone
                                | Block::Tusk
                                | Block::Horn
                                | Block::Scales
                                | Block::Antler
                                | Block::Feather
                        ))
                    && !self.loot[..i].iter().any(|&(b, _)| b == item)
            })
            && (1.0..=6.).contains(&self.speed)
            && (2.0..=12.).contains(&self.alert)
            && (1..=4).contains(&self.group)
            && !self.habitats.is_empty()
            && self.habitats.iter().enumerate().all(|(i, &(b, n))| {
                n > 0
                    && match self.species {
                        Species::Perch => b == Biome::Lake,
                        Species::Herring => b == Biome::Ocean,
                        _ => {
                            !matches!(b, Biome::Ocean | Biome::Lake | Biome::Beach | Biome::Hollow)
                        }
                    }
                    && !self.habitats[..i].iter().any(|h| h.0 == b)
            })
    }
}
fn profiles() -> &'static [Profile] {
    static DATA: OnceLock<Vec<Profile>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut data: Vec<Profile> = crate::data::load_ron("wildlife.ron")
            .unwrap_or_else(|e| panic!("Nie można wczytać danych fauny: {e}"));
        data.sort_by_key(|p| p.species as usize);
        assert!(
            data.len() == Species::ALL.len()
                && data
                    .iter()
                    .zip(Species::ALL)
                    .all(|(p, s)| p.species == s && p.valid()),
            "Nieprawidłowe dane fauny"
        );
        data
    })
}
fn choose(b: Biome, roll: u32) -> Option<Species> {
    let total = profiles().iter().map(|p| p.weight(b)).sum::<u32>();
    let mut draw = roll.checked_rem(total)?;
    for p in profiles() {
        let weight = p.weight(b);
        if draw < weight {
            return Some(p.species);
        }
        draw -= weight;
    }
    None
}

fn center(p: IVec3) -> Vec3 {
    p.as_vec3() + Vec3::new(0.5, 0., 0.5)
}

// The natural floor, never the top of a canopy, player platform or excavation.
fn habitat_cell(w: &World, q: IVec2, species: Species) -> Option<IVec3> {
    let (h, b) = w.habitat(q)?;
    if species.profile().weight(b) == 0 {
        return None;
    }
    if species.swims() {
        let depth = w.water_depth(q);
        if depth < 2 {
            return None;
        }
        let y = -(depth / 2).clamp(1, 4);
        let p = w.settings.canonical(IVec3::new(q.x, y, q.y))?;
        return w.submerged(center(p)).then_some(p);
    }
    let p = w.settings.canonical(IVec3::new(q.x, h + 1, q.y))?;
    if w.edits.get(&p.xz()).is_some_and(|e| {
        e.contains_key(&h)
            || e.range(h + 1..=h + 5)
                .any(|(_, b)| b.is_some_and(Block::solid))
    }) || w.solid(p)
        || w.solid(p + IVec3::Y)
        || w.submerged(center(p))
    {
        return None;
    }
    match w.block(p - IVec3::Y)? {
        Block::Grass => Some(p),
        rock if species == Species::Chamois && (rock.rock() || rock == Block::Snow) => Some(p),
        _ => None,
    }
}

// A tick can span the last part of one step and the beginning of another.
// Keep both segments for rendering, including their different speeds and turns.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Travel {
    from: IVec3,
    to: IVec3,
    progress: f32,
    speed: f32,
    heading: i32,
    phase: f32,
    cycles: f32,
}
impl Travel {
    fn rest(p: IVec3, heading: i32) -> Self {
        Self {
            from: p,
            to: p,
            progress: 1.,
            speed: 0.,
            heading,
            phase: 0.,
            cycles: 1.,
        }
    }

    fn cycle(self) -> f32 {
        (self.phase + self.cycles * self.progress.clamp(0., 1.)).fract()
    }

    fn position(self, w: &World, species: Species) -> Vec3 {
        let start = center(self.from);
        let d = w.settings.delta(start, center(self.to));
        let t = self.progress.clamp(0., 1.);
        let mut pos = start + d * t;
        if d.y != 0. && !species.swims() {
            // Clear the lip before the widest animal's front feet pass it.
            // Reversing the same curve lands the hind feet last downhill.
            let ease = |p: f32| {
                let a = p.clamp(0., 1.);
                a * a * (3. - 2. * a)
            };
            let up = if d.y > 0. { t } else { 1. - t };
            let lift = ease(up / 0.4);
            let across = ease((up - 0.27) / 0.73);
            let offset = Vec3::new(across, lift, across);
            pos = start + d * if d.y > 0. { offset } else { Vec3::ONE - offset };
        }
        if species.swims() {
            pos.y += 0.08 * (t * std::f32::consts::TAU).sin();
        }
        if species == Species::Hare && self.from != self.to {
            pos.y += 0.2 * (std::f32::consts::PI * t).sin();
        }
        if species == Species::Pheasant && self.from != self.to {
            let hop = if self.speed > 2. { 0.48 } else { 0.055 };
            pos.y += hop * (std::f32::consts::PI * t).sin();
        }
        w.settings.cross(&mut pos);
        pos
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct Animal {
    species: Species,
    group: u32,
    hp: u8,
    flash: u8,
    path: Travel,
    previous: Travel,
    // Yaw at either end of the current simulation tick.
    facing: [f32; 2],
    pause: u8,
    flee: u8,
    pursuit: pursuit::Pursuit,
    // Includes both the warning pose and the defensive rush.
    charge: u8,
    // A long frame can advance several fixed steps before contact is tested.
    #[serde(skip)]
    rush_start: Option<Vec3>,
}
impl Animal {
    fn new(species: Species, group: u32, p: IVec3, roll: u32) -> Self {
        let path = Travel::rest(p, (roll % 8) as i32);
        Self {
            species,
            group,
            hp: species.profile().hp,
            flash: 0,
            path,
            previous: path,
            facing: [path.heading as f32 * std::f32::consts::FRAC_PI_4; 2],
            pause: (roll % 24) as u8,
            flee: 0,
            pursuit: default(),
            charge: 0,
            rush_start: None,
        }
    }

    fn turn(&mut self) {
        use std::f32::consts::{FRAC_PI_4, PI, TAU};
        let prev = self.facing[1].rem_euclid(TAU);
        let target = self.path.heading as f32 * FRAC_PI_4;
        let delta = (target - prev + PI).rem_euclid(TAU) - PI;
        let rate = if self.charge > 0 {
            0.92
        } else if self.flee > 0 || self.path.speed > 2. {
            0.79
        } else {
            0.46
        };
        let increment = (delta * 0.81).clamp(-rate, rate);
        self.facing = [
            prev,
            prev + if delta.abs() < 0.035 {
                delta
            } else {
                increment
            },
        ];
    }

    fn pose(&self, path: Travel) -> Pose {
        let frame = (path.cycle() * Pose::STRIDE as f32).round() as usize % Pose::STRIDE;
        if (1..=RUSH_TICKS).contains(&self.charge) {
            return Pose::Charge(frame);
        }
        if path.progress < 1. {
            return if self.species == Species::Pheasant && path.speed > 2. {
                Pose::Flutter(frame)
            } else {
                Pose::Step(frame)
            };
        }
        let dip = if self.charge > RUSH_TICKS {
            (self.species.ready() + 1 - self.charge).min(3)
        } else if self.flee == 0 && !self.species.swims() {
            // Birds peck twice as often as the grazing mammals.
            let beat = if self.species == Species::Pheasant {
                2
            } else {
                1
            };
            let t = self.pause * beat % 12;
            t.min(12 - t)
        } else {
            0
        };
        match dip {
            0 if self.species.swims() => Pose::Step(0),
            n => Pose::Graze((n as usize).min(Pose::BEND)),
        }
    }

    fn motion(&self, elapsed: f32) -> Travel {
        let mut path = self.previous;
        path.progress += path.speed * elapsed;
        if path.progress >= 1. {
            path = self.path;
            path.progress = (path.progress - path.speed * (STEP - elapsed)).clamp(0., 1.);
        }
        path
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize, Clone)]
pub(super) struct Wildlife {
    animals: Vec<Animal>,
    fireflies: Vec<(Vec3, f32)>,
    elapsed: f32,
    ticks: u32,
    // Consumed by the matching pawn before movement in this server frame.
    #[serde(skip)]
    pub(super) warning: Option<(Vec3, &'static str)>,
}

impl Wildlife {
    pub(super) fn valid_replica(&self, s: crate::world::Settings) -> bool {
        (0.0..STEP).contains(&self.elapsed)
            && self.animals.len() <= LIMIT
            && self.fireflies.len() <= 256
            && self
                .fireflies
                .iter()
                .all(|(p, t)| p.is_finite() && t.is_finite())
            && self.animals.iter().all(|a| {
                a.charge <= a.species.ready()
                    && (a.charge == 0 || a.species.can_charge())
                    && a.pursuit.valid()
                    && a.pause <= 48
                    && a.facing.iter().all(|v| v.is_finite())
                    && (1..=a.species.profile().hp).contains(&a.hp)
                    && [a.path, a.previous].iter().all(|path| {
                        (0..8).contains(&path.heading)
                            && (0.0..=1.).contains(&path.progress)
                            && (0.0..=6.).contains(&path.speed)
                            && (0.0..=1.).contains(&path.phase)
                            && (0.0..=2.).contains(&path.cycles)
                            && [path.from, path.to].iter().all(|&p| {
                                s.canonical(p) == Some(p)
                                    && (crate::world::MIN_Y..=crate::world::MAX_Y + 4)
                                        .contains(&p.y)
                            })
                    })
            })
    }
    pub(super) fn ready_to_step(&self, dt: f32) -> bool {
        self.elapsed + dt >= STEP
    }
    #[cfg(test)]
    pub(super) fn tick(&mut self, w: &World, seed: u32, camera: &Transform, quiet: bool, dt: f32) {
        self.tick_group(w, seed, camera, quiet, dt, &[]);
    }
    pub(super) fn tick_group(
        &mut self,
        w: &World,
        seed: u32,
        camera: &Transform,
        quiet: bool,
        dt: f32,
        others: &[crate::game::server::Observer],
    ) {
        for a in &mut self.animals {
            a.rush_start = (1..=RUSH_TICKS + 3)
                .contains(&a.charge)
                .then(|| a.motion(self.elapsed).position(w, a.species));
        }
        self.elapsed += dt.min(0.3);
        while self.elapsed >= STEP {
            self.elapsed -= STEP;
            self.step_group(w, seed, camera, quiet, others);
        }
    }

    #[cfg(test)]
    fn step(&mut self, w: &World, seed: u32, camera: &Transform, quiet: bool) {
        self.step_group(w, seed, camera, quiet, &[]);
    }
    fn step_group(
        &mut self,
        w: &World,
        seed: u32,
        camera: &Transform,
        quiet: bool,
        others: &[crate::game::server::Observer],
    ) {
        let eye = camera.translation;
        self.ticks = self.ticks.wrapping_add(1);
        let roll = hash(seed ^ 0x665a, self.ticks as i32, 0);
        self.update_fireflies(w, eye, seed);
        self.animals.retain_mut(|a| {
            let reach = if a.species.swims() { 28. } else { 42. };
            if w.settings.delta(eye, center(a.path.to)).length_squared() > reach * reach
                && others.iter().all(|o| {
                    w.settings
                        .delta(o.tf.translation, center(a.path.to))
                        .length_squared()
                        > reach * reach
                })
            {
                return false;
            }
            // A new wall or removed floor invalidates the occupied cell.
            if !occupied_cell(w, a.path.to, a.species) {
                if a.path.progress >= 1. || !occupied_cell(w, a.path.from, a.species) {
                    return false;
                }
                a.end_charge();
                a.path = Travel::rest(a.path.from, a.path.heading);
            }
            // Finish a step interrupted by a hit before counting down the
            // warning. Otherwise a slowly walking boar could hit mid-turn.
            if a.charge == a.species.ready() && a.path.progress < 1. {
                a.path.speed = a
                    .path
                    .speed
                    .max(a.species.profile().speed / std::f32::consts::SQRT_2);
            } else {
                a.countdown();
            }
            a.flash = a.flash.saturating_sub(1);
            a.previous = a.path;
            if a.path.progress < 1. {
                if !occupied_cell(w, a.path.from, a.species) {
                    a.path = Travel::rest(a.path.to, a.path.heading);
                    a.previous = a.path;
                } else {
                    let step = DIRECTIONS[a.path.heading as usize];
                    if step_to(w, a.path.from, step, a.species) != Some(a.path.to) {
                        a.end_charge();
                        a.path = Travel::rest(a.path.from, a.path.heading);
                        a.previous = a.path;
                    } else {
                        a.path.progress += a.path.speed * STEP;
                    }
                }
            }
            true
        });
        for i in 0..self.animals.len() {
            let path = self.animals[i].path;
            if path.progress >= 1. {
                let remaining = if path.speed == 0. {
                    STEP
                } else {
                    ((path.progress - 1.) / path.speed).clamp(0., STEP)
                };
                let nearest = self.animals[i].closest(w, center(path.to), eye, quiet, others);
                self.choose_step(w, i, nearest.map(|(eye, _)| eye), hash(roll, i as i32, 1));
                // Even at the maximum profile speed a tick moves at most 0.6 blocks.
                let next = &mut self.animals[i].path;
                next.progress += remaining * next.speed;
            }
            self.animals[i].turn();
        }
        if self.ticks % 12 == 1 && self.animals.len() < LIMIT {
            let index = (self.ticks as usize / 12) % (others.len() + 1);
            let area = others.get(index).map_or(camera, |o| &o.tf);
            self.populate(w, area, roll);
        }
    }

    // Stable anchors avoid random bursts as the camera moves. Each flight
    // stays inside one tested air voxel, including along biome boundaries.
    fn update_fireflies(&mut self, w: &World, eye: Vec3, seed: u32) {
        self.fireflies.clear();
        if !in_hollow(w, eye) {
            return;
        }
        let here = eye.floor().as_ivec3().xz();

        for x in -9..=9 {
            for z in -9..=9 {
                if x * x + z * z > 81 {
                    continue;
                }
                let q = here + IVec2::new(x, z);
                let Some(anchor) = w.settings.canonical(IVec3::new(q.x, 0, q.y)) else {
                    continue;
                };
                let id = hash(seed ^ 0x9a71, anchor.x, anchor.z);
                if !id.is_multiple_of(18) {
                    continue;
                }
                let Some((h, Biome::Hollow)) = w.habitat(q) else {
                    continue;
                };
                let p = IVec3::new(q.x, h + 2, q.y);
                if !w.solid(p) && !w.solid(p - IVec3::Y) {
                    self.fireflies
                        .push((p.as_vec3() + Vec3::splat(0.5), (id % 628) as f32 * 0.01));
                }
            }
        }
    }

    pub(super) fn lights(&self, eye: Vec3) -> impl Iterator<Item = Transform> + '_ {
        let t = self.ticks as f32 * STEP + self.elapsed;
        self.fireflies.iter().filter_map(move |&(origin, phase)| {
            let a = t * 1.6 + phase;
            let pos = origin + Vec3::new(a.cos(), (phase + t * 2.35).sin(), a.sin()) * 0.36;
            let fade = ((9. - pos.distance(eye)) * 0.5).clamp(0., 1.);
            let pulse = 0.64 + 0.36 * (a * 1.7).sin();
            (fade > 0.).then(|| {
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_y(-a))
                    .with_scale(Vec3::splat(fade * pulse))
            })
        })
    }

    fn populate(&mut self, w: &World, camera: &Transform, roll: u32) {
        let eye = camera.translation;
        let diving = w.submerged(eye);
        let radius = w.settings.radius.min(if diving { 15 } else { 30 });
        let near = if diving { 6 } else { 10 };
        let fish = self.animals.iter().filter(|a| a.species.swims()).count();
        let land = self.animals.len() - fish;
        let hunters = self.animals.iter().filter(|a| a.species.predator()).count();
        for attempt in 0..10 {
            let draw = hash(roll, attempt, 2);
            let dir = Vec2::from_angle(draw as f32 * (std::f32::consts::TAU / u32::MAX as f32));
            let distance = near + (draw as i32).rem_euclid(radius - near);
            let q = (eye.xz() + dir * distance as f32).floor().as_ivec2();
            let Some((_, b)) = w.habitat(q) else { continue };
            let Some(species) = choose(b, hash(draw, 0, 3)) else {
                continue;
            };
            let max = u32::from(species.profile().group);
            let count = if species.swims() {
                max.min((WATER_LIMIT - fish) as u32)
            } else {
                let capacity = if species.predator() {
                    (LAND_LIMIT - land).min(3usize.saturating_sub(hunters))
                } else {
                    LAND_LIMIT - land
                };
                (1 + draw % max).min(capacity as u32)
            };
            let before = self.animals.len();
            for member in 0..count {
                let r = hash(draw, member as i32, 4);
                let offset = if member == 0 {
                    IVec2::ZERO
                } else {
                    DIRECTIONS[(r % 8) as usize] * 2
                };
                let Some(p) = habitat_cell(w, q + offset, species) else {
                    continue;
                };
                let d = w.settings.delta(eye, center(p));
                if d.y.abs() > 10.
                    || d.xz().length_squared()
                        < if species.predator() {
                            14. * 14.
                        } else {
                            ((near - 1) * (near - 1)) as f32
                        }
                    || (d.dot(*camera.forward()) > d.length() * 0.55
                        && clear(w, eye, d + Vec3::Y * 0.45))
                    || ![IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                        .into_iter()
                        .any(|v| step_to(w, p, v, species).is_some())
                    || self.animals.iter().any(|a| {
                        let space = if a.group == roll { 1.8 } else { 6. };
                        w.settings
                            .delta(center(a.path.to), center(p))
                            .length_squared()
                            < space * space
                    })
                {
                    continue;
                }
                self.animals.push(Animal::new(species, roll, p, r));
                if self.animals.len() == LIMIT {
                    return;
                }
            }
            if self.animals.len() > before {
                return;
            }
        }
    }

    #[cfg(test)]
    fn charge_contact(&mut self, w: &World, eye: Vec3) -> Option<u8> {
        self.contact(w, eye, 0.)
    }

    pub(super) fn contact(&mut self, w: &World, eye: Vec3, lowering: f32) -> Option<u8> {
        for a in &mut self.animals {
            if !(1..=RUSH_TICKS).contains(&a.charge) {
                continue;
            }
            let heading = DIRECTIONS[a.path.heading as usize].as_vec2().normalize();
            let body = crate::player::body_at(eye, lowering);
            // Sweep the active part of the last tick, including the rendered
            // position. A fast rush can cross the player between two frames.
            let start = a
                .rush_start
                .unwrap_or_else(|| a.motion(self.elapsed).position(w, a.species));
            let end = a.path.position(w, a.species);
            let segment = w.settings.delta(start, end);
            let relative = w.settings.delta(eye, start);
            let t = (-relative.xz().dot(segment.xz()) / segment.xz().length_squared().max(1e-6))
                .clamp(0., 1.);
            let offset = relative + t * segment;
            let muzzle = eye + offset + Vec3::Y * a.species.eye_height();
            let height = muzzle.y.clamp(body.min.y, body.max.y);
            // Aim above the ankle on a step. A ray to the sole would
            // intersect the very block that supports the player.
            let target = Vec3::new(eye.x, height.max(body.min.y + 0.8).min(body.max.y), eye.z);
            let forward = -offset.xz().dot(heading);
            if forward >= -0.05
                && offset.xz().length_squared() <= 1.4_f32.powi(2)
                && (height - muzzle.y).abs() <= 0.53
                && clear(w, eye, muzzle - eye)
                && clear(w, target, muzzle - target)
            {
                a.end_charge();
                return Some(a.species.profile().damage);
            }
        }
        None
    }

    #[cfg(test)]
    fn decide(&mut self, w: &World, i: usize, eye: Vec3, quiet: bool, roll: u32) {
        let a = &self.animals[i];
        let target = a.notices(w, center(a.path.to), eye, quiet).then_some(eye);
        self.choose_step(w, i, target, roll);
    }

    fn choose_step(&mut self, w: &World, i: usize, eye: Option<Vec3>, roll: u32) {
        let a = &self.animals[i];
        let pos = center(a.path.to);
        let profile = a.species.profile();
        let player = eye.map(|eye| w.settings.delta(eye, pos));
        let mut danger = player;
        let mut leader = None;
        let mut prey: Option<Vec3> = None;
        for (j, other) in self.animals.iter().enumerate() {
            if i == j {
                continue;
            }
            let v = w.settings.delta(pos, center(other.path.to));
            if other.group == a.group
                && j < i
                && v.length_squared() > if a.species.swims() { 6. } else { 25. }
            {
                leader = Some(v);
            }
            let hunted = matches!(
                a.species,
                Species::Hare | Species::Pheasant | Species::Deer | Species::Chamois | Species::Fox
            );
            let small = |s| matches!(s, Species::Hare | Species::Pheasant);
            let afraid = (other.species.predator() && hunted)
                || (small(a.species) && other.species == Species::Fox);
            let chase = a.species == Species::Fox && small(other.species);
            if (afraid || chase)
                && v.length_squared() < 49.
                && v.y.abs() <= 2.
                && clear(w, pos + Vec3::Y * 0.4, v)
            {
                if afraid && danger.is_none_or(|d| v.length_squared() < d.length_squared()) {
                    danger = Some(-v);
                } else if chase && prey.is_none_or(|d| v.length_squared() < d.length_squared()) {
                    prey = Some(v);
                }
            }
        }
        let current = &mut self.animals[i];
        let phase = current.path.cycle();
        current.path = Travel::rest(current.path.to, current.path.heading);
        let heading_of = |v: Vec3| (v.x.atan2(v.z) / std::f32::consts::FRAC_PI_4).round() as i32;
        if current.charge > 0 {
            if let Some(d) = player {
                if current.charge > RUSH_TICKS {
                    current.path.heading = heading_of(-d).rem_euclid(8);
                    return;
                }
            } else if current.charge > RUSH_TICKS {
                current.end_charge();
            }
        }
        let charging = current.charge > 0;
        if current.species.predator() {
            // Search the last visible spot, never a hidden player's current location.
            danger = None;
            if let Some(trail) = current.trail(w, pos) {
                if current.recovering() || (!charging && trail.xz().length_squared() < 1.25) {
                    current.path.heading = heading_of(trail).rem_euclid(8);
                    return;
                }
                prey = Some(trail);
            }
        }
        current.flee = if danger.is_some() {
            15
        } else {
            current.flee.saturating_sub(1)
        };
        let running = charging || current.flee > 0 || prey.is_some();
        if !running && leader.is_none() && !current.species.swims() {
            if current.pause > 0 {
                current.pause -= 1;
                return;
            }
            if roll.is_multiple_of(5) {
                current.pause = 12 * (1 + ((roll >> 8) % 4) as u8);
                return;
            }
        }
        let turn = match roll % 5 {
            1 => 1,
            2 => -1,
            _ => 0,
        };
        // A charge commits to the telegraphed direction. Sidestepping works,
        // and a tree or a cliff stops the rush instead of making it turn.
        let mut heading = if charging {
            current.path.heading
        } else {
            danger
                .or(prey.filter(|_| current.flee == 0))
                .or(leader.filter(|_| !running))
                .map_or(current.path.heading + turn, heading_of)
        };
        let from = current.path.from;
        let species = current.species;
        if !charging && let Some(target) = prey.filter(|_| current.flee == 0) {
            let direct = DIRECTIONS[heading.rem_euclid(8) as usize];
            if step_to(w, from, direct, species).is_none_or(|to| self.reserved(to)) {
                if let Some(dir) = self.detour(w, from, species, pos + target, heading) {
                    heading = dir;
                } else {
                    return;
                }
            }
        }
        let sign = if roll & 8 == 0 { 1 } else { -1 };
        let turns = [0, 1, -1, 2, -2, 3, -3, 4];
        for &offset in if charging { &turns[..1] } else { &turns[..] } {
            let heading = (heading + sign * offset).rem_euclid(8);
            let step = DIRECTIONS[heading as usize];
            let Some(to) = step_to(w, from, step, species) else {
                continue;
            };
            let climb = (to.y - from.y).abs();
            if self.reserved(to) {
                continue;
            }
            let current = &mut self.animals[i];
            current.path.to = to;
            current.path.phase = phase;
            current.path.cycles = if species == Species::Hare {
                1.
            } else {
                (step.length_squared() as f32).sqrt() / species.stride_length()
            };
            current.path.heading = heading;
            current.path.progress = 0.;
            let speed = if charging {
                profile.charge_speed
            } else if running {
                profile.speed
            } else {
                profile.speed * 0.29
            };
            current.path.speed = speed / ((step.length_squared() + climb) as f32).sqrt();
            return;
        }
        // A blocked next step must not cancel an in-range bite before
        // life::tick tests contact against each player's body.
        if !charging || player.is_none_or(|d| d.xz().length_squared() > 2.25) {
            self.animals[i].end_charge();
            self.animals[i].pause = 6;
        }
    }
    pub(super) fn flashing(&self, index: usize) -> bool {
        self.animals[index].flash > 0
    }

    pub(super) fn poses<'a>(
        &'a self,
        w: &'a World,
        eye: Vec3,
    ) -> impl Iterator<Item = (Species, Transform, Pose)> + 'a {
        self.animals.iter().map(move |a| {
            let path = a.motion(self.elapsed);
            let pos = path.position(w, a.species);
            let [from, to] = a.facing;
            let turn = from.lerp(to, (self.elapsed / STEP).clamp(0., 1.));
            // Lean into a step and breathe while resting. Use exactly this
            // transform for targeting, including during turns on the spot.
            let step = if path.from != path.to {
                (path.progress * std::f32::consts::PI).sin()
            } else {
                0.
            };
            let mut rotation = Quat::from_rotation_y(turn);
            if !a.species.swims() {
                let time = (self.ticks % 4096) as f32 * STEP + self.elapsed;
                let breath = (2.3 * time + ((a.group % 37) as f32)).sin();
                let slope = (path.from.y - path.to.y) as f32;
                let pitch = 0.15 * slope * step + 0.009 * breath;
                rotation *= Quat::from_rotation_x(pitch);
            }
            let tf = Transform::from_translation(eye + w.settings.delta(eye, pos))
                .with_rotation(rotation);
            let frame = a.pose(path);
            (a.species, tf, frame)
        })
    }
}

// Isolated smoke fixture. Normal population always goes through habitat_cell().
impl Encounter {
    pub(crate) fn preview_predators(&mut self) {
        use Species::*;
        self.preview_wildlife(&[
            (Wolf, IVec3::new(-1, 4, 0), 0),
            (Bear, IVec3::new(1, 4, 0), 0),
        ]);
        for a in &mut self.wildlife.animals {
            a.charge = RUSH_TICKS;
        }
    }

    pub(crate) fn preview_charge(&mut self) {
        use Species::*;
        self.preview_wildlife(&[
            (Boar, IVec3::new(-1, 4, 5), 2),
            (Chamois, IVec3::new(0, 4, 3), 2),
        ]);
        for a in &mut self.wildlife.animals {
            a.path.to += IVec3::X;
            a.path.progress = 0.25;
            a.path.speed = a.species.profile().charge_speed;
            a.previous = a.path;
            a.charge = RUSH_TICKS;
        }
    }

    pub(crate) fn preview_flight(&mut self) {
        use Species::*;
        let start = IVec3::new(0, 4, 5);
        self.preview_wildlife(&[(Fox, start - IVec3::X, 2), (Pheasant, start, 2)]);
        let bird = &mut self.wildlife.animals[1];
        bird.path.to += IVec3::X;
        bird.path.speed = bird.species.profile().speed;
        bird.path.progress = 0.5;
        bird.previous = bird.path;
    }

    pub(crate) fn preview_wildlife(&mut self, specimens: &[(Species, IVec3, u32)]) {
        self.wildlife.animals = specimens
            .iter()
            .map(|&(s, pos, heading)| {
                let mut animal = Animal::new(s, 0, pos, heading);
                animal.pause = if s == Species::Boar { 6 } else { 0 };
                animal
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    #[test]
    fn grazing_and_flight_use_each_species_baked_poses() {
        for s in Species::ALL {
            let poses = Pose::sequence(s).collect::<Vec<_>>();
            assert!(poses.iter().enumerate().all(|(i, p)| i == p.index()));
            let mut a = Animal::new(s, 0, IVec3::ZERO, 0);
            let mut previous = 0.;
            for t in (0..=48).rev() {
                a.pause = t;
                let pose = a.pose(a.path);
                assert!(poses.contains(&pose));
                assert!((pose.bend() - previous).abs() <= 0.5);
                previous = pose.bend();
            }
            assert_eq!(previous, 0.);
            a.path.progress = 0.5;
            a.path.speed = s.profile().speed * 0.29;
            assert_eq!(a.pose(a.path), Pose::Step(Pose::STRIDE / 2));
            a.path.speed = s.profile().speed;
            let burst = a.pose(a.path);
            assert!(poses.contains(&burst));
            assert_eq!(burst == Pose::Flutter(Pose::STRIDE / 2), s == Pheasant);
            if s.profile().damage > 0 {
                a.charge = RUSH_TICKS;
                assert_eq!(a.pose(a.path), Pose::Charge(Pose::STRIDE / 2));
                assert!(poses.contains(&a.pose(a.path)));
            }
            if matches!(s, Deer | Chamois) {
                let b = s.body(Pose::Step(0)).unwrap();
                for pose in poses {
                    let p = s.body(pose).unwrap();
                    assert!(
                        (b.face.distance(b.shoulder) - p.face.distance(p.shoulder)).abs() < 0.00001
                    );
                }
            }
        }
    }

    #[test]
    fn habitat_weights_and_validation() {
        for b in [Biome::Beach, Biome::Hollow] {
            assert_eq!(choose(b, 0), None);
        }
        for r in 0..64 {
            assert_eq!(choose(Biome::Lake, r), Some(Perch));
            assert_eq!(choose(Biome::Ocean, r), Some(Herring));
            assert_eq!(choose(Biome::Marsh, r), Some(Boar));
            assert_eq!(choose(Biome::Peaks, r), Some(Chamois));
            assert!(matches!(
                choose(Biome::Meadow, r),
                Some(Fox | Hare | Deer | Pheasant)
            ));
        }
        for s in Species::ALL {
            assert!(s.profile().valid());
            assert!(
                s.profile()
                    .habitats
                    .iter()
                    .any(|&(b, _)| (0..64).any(|r| choose(b, r) == Some(s)))
            );
        }
        let mut p: Profile = ron::from_str(
            "(species:Fox,hp:4,combat_xp:3,loot:[(FoxPelt,1)],speed:3.0,alert:4.0,group:1,habitats:[(Forest,1)])",
        )
        .unwrap();
        p.habitats.push((Biome::Forest, 1));
        assert!(!p.valid());
        p.habitats.pop();
        assert!(p.valid());
        p.loot.push((Block::FoxPelt, 1));
        assert!(!p.valid());
        p.loot.pop();
        p.loot[0].1 = 0;
        assert!(!p.valid());
        p.loot[0].1 = 1;
        p.charge_speed = 4.;
        assert!(!p.valid());
        p.species = Boar;
        p.damage = 2;
        p.combat_xp = 15;
        assert!(p.valid());
        p.charge_speed = p.speed - 0.1;
        assert!(!p.valid());
        p.charge_speed = 4.;
        p.species = Wolf;
        assert!(!p.valid());
        p.hunt = Some(Hunt {
            range: 3.,
            windup: 5,
            recovery: 13,
        });
        assert!(p.valid());
        p.hunt.as_mut().unwrap().range = p.alert + 1.;
        assert!(!p.valid());
        p.hunt = None;
        p.species = Boar;
        p.hp = 0;
        assert!(!p.valid());
        p.hp = 4;
        p.speed = f32::NAN;
        assert!(!p.valid());
    }

    #[test]
    fn populations_stay_bounded_in_habitat_and_clear_after_edits() {
        for (radius, wrap) in [(16, true), (19, false), (128, true)] {
            let mut w = World::generate(42, crate::world::Settings { radius, wrap });
            let camera = Transform::from_translation(w.spawn());
            let mut wildlife = Wildlife::default();
            let mut moved = false;
            for _ in 0..320 {
                wildlife.step(&w, 42, &camera, false);
                assert!(wildlife.animals.len() <= LIMIT);
                for (i, a) in wildlife.animals.iter().enumerate() {
                    assert!(occupied_cell(&w, a.path.to, a.species));
                    assert!(
                        wildlife.animals[..i]
                            .iter()
                            .all(|other| other.path.to != a.path.to)
                    );
                    assert!((a.path.to.y - a.path.from.y).abs() <= 1);
                    let d = w.settings.delta(center(a.path.from), center(a.path.to));
                    assert!(d.length_squared() <= 2.);
                    moved |= a.path.from != a.path.to;
                    let p = a.motion(0.05).position(&w, a.species);
                    assert_eq!(w.submerged(p + Vec3::Y * 0.5), a.species.swims());
                    assert!(w.solid_at(p + Vec3::Y * 0.5).is_none());
                }
            }
            assert!(moved);
            let animal = &wildlife.animals[0];
            let p = animal.path.to;
            w.set(p, Some(Block::Bricks));
            assert_ne!(habitat_cell(&w, p.xz(), animal.species), Some(p));
            wildlife.step(&w, 42, &camera, false);
            assert!(
                wildlife
                    .animals
                    .iter()
                    .all(|a| a.path.to != p && a.path.from != p)
            );
            let sky = Transform::from_xyz(0., 500., 0.);
            wildlife.step(&w, 42, &sky, false);
            assert!(wildlife.animals.is_empty());
        }
    }

    #[test]
    fn schools_follow_their_water_body_and_displaced_water() {
        let mut world = World::generate(0, default());
        let lake = IVec2::new(-6, -31);
        let ocean = IVec2::new(1670, 28);
        for (q, species, wrong) in [(lake, Perch, Herring), (ocean, Herring, Perch)] {
            let fish = habitat_cell(&world, q, species).unwrap();
            assert!(world.submerged(center(fish)));
            assert_eq!(habitat_cell(&world, q, wrong), None);
            assert_eq!(habitat_cell(&world, q, Fox), None);
            world.set(fish.with_y(-1), Some(Block::Bricks));
            assert_eq!(habitat_cell(&world, q, species), None);
            world.set(fish.with_y(-1), None);
            assert_eq!(habitat_cell(&world, q, species), Some(fish));
        }
    }

    #[test]
    fn pheasant_flushes_away_from_a_fox_and_lands() {
        let w = World::generate(0, default());
        let p = habitat_cell(&w, IVec2::ZERO, Pheasant).unwrap();
        let mut wildlife = Wildlife::default();
        wildlife.animals.push(Animal::new(Pheasant, 1, p, 20));
        wildlife
            .animals
            .push(Animal::new(Fox, 2, p + IVec3::Z * 4, 0));
        wildlife.decide(&w, 0, center(p) + Vec3::Y * 15., false, 9);
        let mut path = wildlife.animals[0].path;
        assert_eq!(path.to, p - IVec3::Z);
        path.progress = 0.5;
        assert!(path.position(&w, Pheasant).y > p.y as f32 + 0.4);
        path.progress = 1.;
        assert!(
            path.position(&w, Pheasant)
                .abs_diff_eq(center(path.to), 0.0001)
        );
    }

    #[test]
    fn crouching_and_predators_change_the_escape_response() {
        let w = World::generate(0, default());
        let p = habitat_cell(&w, IVec2::ZERO, Hare).unwrap();
        let eye = center(p) - Vec3::X * 4. + Vec3::Y * 1.6;
        let mut wildlife = Wildlife::default();
        wildlife.animals.push(Animal::new(Hare, 1, p, 20));
        wildlife.decide(&w, 0, eye, true, 9);
        assert_eq!(wildlife.animals[0].path.to, p);
        wildlife.decide(&w, 0, eye, false, 9);
        assert_eq!(wildlife.animals[0].path.to, p + IVec3::X);
        wildlife.animals[0] = Animal::new(Hare, 1, p, 20);
        wildlife
            .animals
            .push(Animal::new(Fox, 2, p + IVec3::Z * 4, 20));
        wildlife.decide(&w, 0, eye, true, 9);
        assert_eq!(wildlife.animals[0].path.to, p - IVec3::Z);
        wildlife.decide(&w, 1, eye + Vec3::Y * 20., false, 9);
        assert_eq!(wildlife.animals[1].path.to, p + IVec3::Z * 3);
    }
}

#[cfg(test)]
mod simulation {
    use super::*;

    #[test]
    fn a_fleeing_hare_keeps_its_speed_across_cell_and_tick_boundaries() {
        let w = World::generate(0, default());
        let p = habitat_cell(&w, IVec2::ZERO, Species::Hare).unwrap();
        let start = center(p);
        let camera = Transform::from_translation(start - Vec3::X + Vec3::Y * 1.6);
        let mut wildlife = Wildlife::default();
        wildlife.animals.push(Animal::new(Species::Hare, 0, p, 2));
        for i in 0..8 {
            wildlife.tick(&w, 0, &camera, false, STEP);
            let a = &wildlife.animals[0];
            for frame in 0..=10 {
                let dt = STEP * frame as f32 / 10.;
                let pos = a.motion(dt).position(&w, a.species);
                let traveled = (i as f32 * STEP + dt) * a.species.profile().speed;
                assert!((pos.x - start.x - traveled).abs() < 0.0001);
                assert_eq!(pos.z, start.z);
            }
        }
    }

    #[test]
    fn a_step_across_the_world_seam_keeps_the_nearest_rendered_copy() {
        let w = World::generate(
            42,
            crate::world::Settings {
                radius: 16,
                wrap: true,
            },
        );
        let p = IVec3::new(15, 4, 0);
        let mut a = Animal::new(Species::Fox, 0, p, 2);
        a.path.to = p.with_x(-16);
        a.path.speed = 3.;
        a.path.progress = 0.4;
        a.previous = a.path;
        a.path.progress += STEP * a.path.speed;
        let mut wildlife = Wildlife::default();
        wildlife.animals.push(a);
        for i in 0..=10 {
            wildlife.elapsed = i as f32 * STEP / 10.;
            let (_, tf, _) = wildlife.poses(&w, Vec3::new(14., 5., 0.)).next().unwrap();
            assert!((tf.translation.x - (15.9 + wildlife.elapsed * 3.)).abs() < 0.0001);
        }
    }

    #[test]
    fn hollow_flights_stay_in_open_cells_and_respond_to_building() {
        let mut w = World::generate(0, default());
        let mut wildlife = Wildlife::default();
        let eye = crate::smoke::HOLLOW_EYE;
        let camera = Transform::from_translation(eye);
        let mut occupied = None;
        for _ in 0..60 {
            wildlife.tick(&w, 0, &camera, false, STEP);
            let mut visible = 0;
            for tf in wildlife.lights(eye) {
                let p = tf.translation;
                assert!(in_hollow(&w, p));
                if p.z < eye.z && clear(&w, eye, p - eye) {
                    occupied = Some(p.floor().as_ivec3());
                    visible += 1;
                }
            }
            assert!(visible > 0);
        }
        let cell = occupied.unwrap();
        w.set(cell, Some(Block::Bricks));
        wildlife.tick(&w, 0, &camera, false, STEP);
        assert!(
            wildlife
                .lights(eye)
                .all(|tf| tf.translation.floor().as_ivec3() != cell)
        );
    }

    #[test]
    fn schools_spawn_and_swim_without_intersecting_the_bed() {
        let w = World::generate(0, default());
        let mut wildlife = Wildlife::default();
        for (x, z, expected) in [(-6., -31., Species::Perch), (1670., 28., Species::Herring)] {
            let camera = Transform::from_xyz(x, -1.5, z);
            let mut seen = false;
            for _ in 0..360 {
                wildlife.tick(&w, 0, &camera, false, STEP);
                let mut swimming = 0;
                for a in &wildlife.animals {
                    if !a.species.swims() {
                        continue;
                    }
                    swimming += 1;
                    seen |= a.species == expected && a.path.from != a.path.to;
                    for t in [0., 0.05, 0.099] {
                        let p = a.motion(t).position(&w, a.species) + Vec3::Y * 0.5;
                        assert!(w.submerged(p));
                        assert!(w.solid_at(p).is_none());
                        assert!(
                            a.species
                                .profile()
                                .weight(w.habitat(p.floor().as_ivec3().xz()).unwrap().1)
                                > 0
                        );
                    }
                }
                assert!(swimming <= WATER_LIMIT && wildlife.animals.len() - swimming <= LAND_LIMIT);
            }
            assert!(seen, "{expected:?}");
        }
    }

    #[test]
    fn observation_respects_obstacles_and_active_time() {
        let mut w = World::generate(0, default());
        let mut e = Encounter::default();
        let p = IVec3::new(0, 4, -3);
        e.wildlife.animals.push(Animal::new(Species::Fox, 1, p, 0));
        let target = center(p) + Vec3::Y * 0.4;
        let eye = target + Vec3::Z * 5.;
        let camera = Transform::from_translation(eye);
        e.wildlife.tick(&w, 0, &camera, false, 0.);
        assert_eq!(e.wildlife.ticks, 0);
        assert_eq!(
            e.animal_target(&w, eye, Vec3::NEG_Z, 18.)
                .map(|hit| (hit.pos, hit.species)),
            Some((target, Species::Fox))
        );
        assert!(e.animal_target(&w, eye, Vec3::Z, 18.).is_none());
        w.set(p + IVec3::Z, Some(Block::Bricks));
        assert!(e.animal_target(&w, eye, Vec3::NEG_Z, 18.).is_none());
    }

    #[test]
    #[ignore = "manual timing, run in release with one test thread"]
    fn wildlife_benchmark() {
        let w = World::generate(0, default());
        for eye in [
            w.spawn(),
            Vec3::new(-6., -2., -31.),
            Vec3::new(-279.5, 5.55, -95.5),
        ] {
            let camera = Transform::from_translation(eye);
            let mut wildlife = Wildlife::default();
            let mut samples = Vec::new();
            for _ in 0..8 {
                let start = std::time::Instant::now();
                for _ in 0..1000 {
                    wildlife.step(&w, 0, &camera, false);
                    for pose in wildlife.poses(&w, eye) {
                        std::hint::black_box(pose);
                    }
                    for light in wildlife.lights(eye) {
                        std::hint::black_box(light);
                    }
                }
                samples.push(start.elapsed().as_micros());
            }
            samples.sort_unstable();
            println!(
                "eye {eye:?}: {} animals, {:.2} us/tick",
                wildlife.animals.len(),
                (samples[3] + samples[4]) as f64 / 2000.
            );
        }
    }
}
