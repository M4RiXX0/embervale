//! Local, transient wildlife. Terrain queries run on a fixed tick. Rendering
//! interpolates between reserved foot positions with the shortest wrapped delta.
use super::*;
mod hunting;
use crate::world::{Biome, hash};
use std::sync::OnceLock;

// A full shoal must not displace all nearby woodland animals (or vice versa).
const LAND_LIMIT: usize = 12;
const WATER_LIMIT: usize = 10;
const LIMIT: usize = LAND_LIMIT + WATER_LIMIT;
const STEP: f32 = 0.1;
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
pub(crate) enum Species {
    Fox,
    Boar,
    Hare,
    Chamois,
    Deer,
    Perch,
    Herring,
}
/// Dimensions used by both the baked quadruped meshes and their targeting boxes.
pub(crate) struct Body {
    pub width: f32,
    pub length: f32,
    pub belly: f32,
    pub depth: f32,
    pub head: f32,
    pub face: Vec3,
}

impl Species {
    pub const ALL: [Self; 7] = [
        Self::Fox,
        Self::Boar,
        Self::Hare,
        Self::Chamois,
        Self::Deer,
        Self::Perch,
        Self::Herring,
    ];
    pub fn swims(self) -> bool {
        matches!(self, Self::Perch | Self::Herring)
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::Fox => "mob.fox",
            Self::Boar => "mob.boar",
            Self::Hare => "mob.hare",
            Self::Chamois => "mob.chamois",
            Self::Deer => "mob.deer",
            Self::Perch => "mob.perch",
            Self::Herring => "mob.herring",
        }
    }
    pub(crate) fn body(self, feeding: bool) -> Option<Body> {
        let (width, length, belly, depth, head, neck) = match self {
            Self::Fox => (0.31, 0.68, 0.25, 0.30, 0.31, 0.13),
            Self::Boar => (0.55, 0.94, 0.24, 0.54, 0.40, -0.02),
            Self::Hare => (0.23, 0.36, 0.10, 0.23, 0.21, 0.13),
            Self::Deer => (0.43, 0.90, 0.58, 0.45, 0.32, 0.41),
            Self::Chamois => (0.45, 0.81, 0.44, 0.45, 0.31, 0.41),
            Self::Perch | Self::Herring => return None,
        };
        let y = if feeding {
            head * 0.73
        } else {
            belly + depth * 0.5 + neck
        };
        let z = length * 0.5 + head * 0.33 + if feeding { 0.14 } else { 0. };
        Some(Body {
            width,
            length,
            belly,
            depth,
            head,
            face: Vec3::new(0., y, z),
        })
    }

    fn profile(self) -> &'static Profile {
        &profiles()[self as usize]
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    species: Species,
    hp: u8,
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
            && !self.loot.is_empty()
            && self.loot.iter().enumerate().all(|(i, &(item, count))| {
                (1..=crate::pack::LIMIT).contains(&count)
                    && matches!(
                        item,
                        Block::RawMeat
                            | Block::Bone
                            | Block::Hide
                            | Block::Fur
                            | Block::Tusk
                            | Block::Horn
                            | Block::RawFish
                            | Block::Scales
                    )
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
                        _ => !matches!(
                            b,
                            Biome::Legacy
                                | Biome::Ocean
                                | Biome::Lake
                                | Biome::Beach
                                | Biome::Hollow
                        ),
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

fn delta(w: &World, from: Vec3, to: Vec3) -> Vec3 {
    let mut d = to - from;
    w.settings.cross(&mut d);
    d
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
    if w.edits
        .get(&p.xz())
        .is_some_and(|e| e.contains_key(&h) || e.range(h + 1..=h + 5).any(|(_, b)| b.is_some()))
        || w.solid(p)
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

fn step_to(w: &World, from: IVec3, step: IVec2, species: Species) -> Option<IVec3> {
    let to = habitat_cell(w, from.xz() + step, species)?;
    let climb = (to.y - from.y).abs();
    let lower = if to.y > from.y { from } else { to };
    if climb > 1 || (climb != 0 && !species.swims() && w.solid(lower + IVec3::Y * 2)) {
        return None;
    }
    // Never cut diagonally through tree trunks or a cliff corner.
    if step.x != 0
        && step.y != 0
        && (climb != 0
            || [step.with_x(0), step.with_y(0)]
                .into_iter()
                .any(|v| habitat_cell(w, from.xz() + v, species).is_none_or(|p| p.y != from.y)))
    {
        return None;
    }
    Some(to)
}

// A tick can span the last part of one step and the beginning of another.
// Keep both segments for rendering, including their different speeds and turns.
#[derive(Clone, Copy)]
struct Travel {
    from: IVec3,
    to: IVec3,
    progress: f32,
    speed: f32,
    heading: i32,
    previous_heading: i32,
}
impl Travel {
    fn rest(p: IVec3, heading: i32) -> Self {
        Self {
            from: p,
            to: p,
            progress: 1.,
            speed: 0.,
            heading,
            previous_heading: heading,
        }
    }

    fn position(self, w: &World, species: Species) -> Vec3 {
        let start = center(self.from);
        let d = delta(w, start, center(self.to));
        let t = self.progress;
        let mut pos = start + d * t;
        // Front feet rise before an uphill step, hind feet land last downhill.
        let lift = if species.swims() {
            t
        } else if d.y > 0. {
            (t * 3.).min(1.)
        } else {
            (t * 3. - 2.).max(0.)
        };
        pos.y = start.y + d.y * lift;
        if species.swims() {
            pos.y += 0.08 * (t * std::f32::consts::TAU).sin();
        }
        if species == Species::Hare && self.from != self.to {
            pos.y += 0.2 * (std::f32::consts::PI * t).sin();
        }
        w.settings.cross(&mut pos);
        pos
    }
}

struct Animal {
    species: Species,
    group: u32,
    hp: u8,
    flash: u8,
    path: Travel,
    previous: Travel,
    pause: u8,
    flee: u8,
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
            pause: (roll % 24) as u8,
            flee: 0,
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

#[derive(Default)]
pub(super) struct Wildlife {
    animals: Vec<Animal>,
    fireflies: Vec<(Vec3, f32)>,
    elapsed: f32,
    ticks: u32,
}

impl Wildlife {
    pub(super) fn tick(&mut self, w: &World, seed: u32, camera: &Transform, quiet: bool, dt: f32) {
        self.elapsed += dt.min(0.3);
        while self.elapsed >= STEP {
            self.elapsed -= STEP;
            self.step(w, seed, camera, quiet);
        }
    }

    fn step(&mut self, w: &World, seed: u32, camera: &Transform, quiet: bool) {
        let eye = camera.translation;
        self.ticks = self.ticks.wrapping_add(1);
        let roll = hash(seed ^ 0x665a, self.ticks as i32, 0);
        self.update_fireflies(w, eye, seed);
        self.animals.retain_mut(|a| {
            let reach = if a.species.swims() { 28. } else { 42. };
            if delta(w, eye, center(a.path.to)).length_squared() > reach * reach {
                return false;
            }
            // A new wall or removed floor invalidates the occupied cell.
            if habitat_cell(w, a.path.to.xz(), a.species) != Some(a.path.to) {
                return false;
            }
            a.flash = a.flash.saturating_sub(1);
            a.previous = a.path;
            if a.path.progress < 1. {
                if habitat_cell(w, a.path.from.xz(), a.species) != Some(a.path.from) {
                    return false;
                }
                a.path.progress += a.path.speed * STEP;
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
                self.decide(w, i, eye, quiet, hash(roll, i as i32, 1));
                // Even at the maximum profile speed a tick moves at most 0.6 blocks.
                let next = &mut self.animals[i].path;
                next.progress += remaining * next.speed;
            }
        }
        if self.ticks % 12 == 1 && self.animals.len() < LIMIT {
            self.populate(w, camera, roll);
        }
    }

    // Stable anchors avoid random bursts as the camera moves. Each flight
    // stays inside one tested air voxel, including along biome boundaries.
    fn update_fireflies(&mut self, w: &World, eye: Vec3, seed: u32) {
        self.fireflies.clear();
        if !haunted(w, eye) {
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
                (1 + draw % max).min((LAND_LIMIT - land) as u32)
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
                let d = delta(w, eye, center(p));
                if d.y.abs() > 10.
                    || d.xz().length_squared() < ((near - 1) * (near - 1)) as f32
                    || (d.dot(*camera.forward()) > d.length() * 0.55
                        && clear(w, eye, d + Vec3::Y * 0.45))
                    || ![IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
                        .into_iter()
                        .any(|v| step_to(w, p, v, species).is_some())
                    || self.animals.iter().any(|a| {
                        let space = if a.group == roll { 1.8 } else { 6. };
                        delta(w, center(a.path.to), center(p)).length_squared() < space * space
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

    fn decide(&mut self, w: &World, i: usize, eye: Vec3, quiet: bool, roll: u32) {
        let a = &self.animals[i];
        let pos = center(a.path.to);
        let profile = a.species.profile();
        let d = delta(w, eye, pos);
        let alert = profile.alert
            * if a.flee > 0 {
                2.
            } else if quiet {
                0.5
            } else {
                1.
            };
        let mut danger =
            (d.length_squared() < alert * alert && clear(w, eye, d + Vec3::Y * 0.4)).then_some(d);
        let mut leader = None;
        let mut prey = None;
        for (j, other) in self.animals.iter().enumerate() {
            if i == j {
                continue;
            }
            let v = delta(w, pos, center(other.path.to));
            if other.group == a.group
                && j < i
                && v.length_squared() > if a.species.swims() { 6. } else { 25. }
            {
                leader = Some(v);
            }
            if v.length_squared() < 49.
                && v.y.abs() <= 2.
                && matches!(
                    (a.species, other.species),
                    (Species::Hare, Species::Fox) | (Species::Fox, Species::Hare)
                )
                && clear(w, pos + Vec3::Y * 0.4, v)
            {
                match (a.species, other.species) {
                    (Species::Hare, Species::Fox) => danger = Some(-v),
                    (Species::Fox, Species::Hare) => prey = Some(v),
                    _ => {}
                }
            }
        }
        let current = &mut self.animals[i];
        current.path = Travel::rest(current.path.to, current.path.heading);
        current.flee = if danger.is_some() {
            15
        } else {
            current.flee.saturating_sub(1)
        };
        let running = current.flee > 0 || prey.is_some();
        if !running && leader.is_none() && !current.species.swims() {
            if current.pause > 0 {
                current.pause -= 1;
                return;
            }
            if roll.is_multiple_of(5) {
                current.pause = 8 + ((roll >> 8) % 42) as u8;
                return;
            }
        }
        let turn = (roll % 3) as i32 - 1;
        let heading = danger
            .or(prey.filter(|_| current.flee == 0))
            .or(leader.filter(|_| !running))
            .map_or(current.path.heading + turn, |v| {
                (v.x.atan2(v.z) / std::f32::consts::FRAC_PI_4).round() as i32
            });
        let from = current.path.from;
        let species = current.species;
        let sign = if roll & 8 == 0 { 1 } else { -1 };
        for offset in [0, 1, -1, 2, -2, 3, -3, 4] {
            let heading = (heading + sign * offset).rem_euclid(8);
            let step = DIRECTIONS[heading as usize];
            let Some(to) = step_to(w, from, step, species) else {
                continue;
            };
            let climb = (to.y - from.y).abs();
            if self
                .animals
                .iter()
                .any(|b| b.path.to == to || b.path.from == to)
            {
                continue;
            }
            let current = &mut self.animals[i];
            current.path.to = to;
            current.path.previous_heading = current.path.heading;
            current.path.heading = heading;
            current.path.progress = 0.;
            let speed = if running {
                profile.speed
            } else {
                profile.speed * 0.29
            };
            current.path.speed = speed / ((step.length_squared() + climb) as f32).sqrt();
            return;
        }
        self.animals[i].pause = 6;
    }
    pub(super) fn flashing(&self, index: usize) -> bool {
        self.animals[index].flash > 0
    }

    pub(super) fn poses<'a>(
        &'a self,
        w: &'a World,
        eye: Vec3,
    ) -> impl Iterator<Item = (Species, Transform, usize)> + 'a {
        self.animals.iter().map(move |a| {
            let path = a.motion(self.elapsed);
            let pos = path.position(w, a.species);
            let facing =
                |heading: i32| Quat::from_rotation_y(heading as f32 * std::f32::consts::FRAC_PI_4);
            let turn = (path.progress * 3.).min(1.);
            let tf = Transform::from_translation(eye + delta(w, eye, pos))
                .with_rotation(facing(path.previous_heading).slerp(facing(path.heading), turn));
            let frame = if path.progress < 1. {
                (path.progress * 8.) as usize
            } else if a.pause > 6 {
                8
            } else {
                0
            };
            (a.species, tf, frame)
        })
    }
}

// Isolated smoke fixture. Normal population always goes through habitat_cell().
impl Encounter {
    pub(crate) fn preview_wildlife(&mut self, specimens: &[(Species, IVec3, u32)]) {
        self.wildlife.animals = specimens
            .iter()
            .map(|&(s, pos, heading)| Animal::new(s, 0, pos, heading))
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Species::*;

    #[test]
    fn habitat_weights_and_validation() {
        for b in [Biome::Beach, Biome::Legacy, Biome::Hollow] {
            assert_eq!(choose(b, 0), None);
        }
        for r in 0..64 {
            assert_eq!(choose(Biome::Lake, r), Some(Perch));
            assert_eq!(choose(Biome::Ocean, r), Some(Herring));
            assert_eq!(choose(Biome::Marsh, r), Some(Boar));
            assert_eq!(choose(Biome::Peaks, r), Some(Chamois));
            assert!(matches!(choose(Biome::Meadow, r), Some(Fox | Hare | Deer)));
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
            "(species:Fox,hp:4,loot:[(Fur,1)],speed:3.0,alert:4.0,group:1,habitats:[(Forest,1)])",
        )
        .unwrap();
        p.habitats.push((Biome::Forest, 1));
        assert!(!p.valid());
        p.habitats.pop();
        assert!(p.valid());
        p.loot.push((Block::Fur, 1));
        assert!(!p.valid());
        p.loot.pop();
        p.loot[0].1 = 0;
        assert!(!p.valid());
        p.loot[0].1 = 1;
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
                    assert_eq!(habitat_cell(&w, a.path.to.xz(), a.species), Some(a.path.to));
                    assert!(
                        wildlife.animals[..i]
                            .iter()
                            .all(|other| other.path.to != a.path.to)
                    );
                    assert!((a.path.to.y - a.path.from.y).abs() <= 1);
                    let d = delta(&w, center(a.path.from), center(a.path.to));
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
        let ocean = IVec2::new(-18, 28);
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
        let eye = Vec3::new(313.5, 4.6, 109.5);
        let camera = Transform::from_translation(eye);
        let mut occupied = None;
        for _ in 0..60 {
            wildlife.tick(&w, 0, &camera, false, STEP);
            let mut visible = 0;
            for tf in wildlife.lights(eye) {
                let p = tf.translation;
                assert!(haunted(&w, p));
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
        for (x, z, expected) in [(-6., -31., Species::Perch), (-18., 28., Species::Herring)] {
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
