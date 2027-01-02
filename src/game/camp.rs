//! Campfires and hearths are ordinary blocks. Only fuel and meals in progress need extra state.
use super::{Block, Pack, Session, Stats};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub output: Block,
    pub ingredients: Vec<(Block, u8)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Camp {
    recipes: Vec<Recipe>,
    stations: [Recipe; 2],
    fuel: Vec<(Block, f32)>,
    campfire_capacity: f32,
    capacity: f32,
    hearth_speed: f32,
    roast_seconds: f32,
    fish_seconds: f32,
}

impl Camp {
    fn valid(&self) -> bool {
        (1.0..=3600.).contains(&self.capacity)
            && (1.0..self.capacity).contains(&self.campfire_capacity)
            && (1.0..=8.0).contains(&self.hearth_speed)
            && (1.0..=self.campfire_capacity).contains(&self.fish_seconds)
            && (1.0..=self.campfire_capacity).contains(&self.roast_seconds)
            && !self.fuel.is_empty()
            && self.fuel.iter().enumerate().all(|(i, &(b, seconds))| {
                matches!(
                    b,
                    Block::Stick | Block::Bark | Block::Branch | Block::Planks
                ) && (1.0..=self.campfire_capacity).contains(&seconds)
                    && self.fuel[..i].iter().all(|&(other, _)| b != other)
            })
            && (4..=8).contains(&self.recipes.len())
            && [
                Block::Campfire,
                Block::Hearth,
                Block::SmallBackpack,
                Block::LargeBackpack,
            ]
            .iter()
            .all(|b| self.recipes.iter().any(|r| r.output == *b))
            && self.recipes.iter().all(|r| {
                matches!(
                    r.output,
                    Block::Campfire
                        | Block::Hearth
                        | Block::Waterskin
                        | Block::TrailMeal
                        | Block::SmallBackpack
                        | Block::LargeBackpack
                )
            })
            && [Block::ToolBench, Block::Armorer]
                .iter()
                .all(|&b| self.stations.iter().any(|r| r.output == b))
            && self.stations.iter().all(|r| {
                r.ingredients.iter().all(|(b, _)| {
                    matches!(
                        b,
                        Block::Planks | Block::Stone | Block::Pebble | Block::Stick | Block::Rope
                    )
                })
            })
            && self.recipes.iter().chain(&self.stations).all(|r| {
                (1..=3).contains(&r.ingredients.len())
                    && r.ingredients.iter().enumerate().all(|(i, &(b, n))| {
                        b.stackable()
                            && b != r.output
                            && (1..=crate::pack::LIMIT).contains(&n)
                            && r.ingredients[..i].iter().all(|&(other, _)| b != other)
                    })
            })
    }
}

fn balance() -> &'static Camp {
    static DATA: OnceLock<Camp> = OnceLock::new();
    DATA.get_or_init(|| {
        let c: Camp = crate::data::load_ron("camp.ron").expect("camp.ron");
        assert!(c.valid(), "Invalid camp recipes, fuel or cooking times");
        c
    })
}

pub fn recipes() -> &'static [Recipe] {
    &balance().recipes
}

pub fn stations() -> &'static [Recipe] {
    &balance().stations
}

pub fn cookable(item: Block) -> Option<Block> {
    use Block::*;
    match item {
        WolfMeat | BearMeat | FoxMeat | BoarMeat | HareMeat | ChamoisMeat | PheasantMeat
        | Venison => Some(Roast),
        RawPerch | RawHerring => Some(GrilledFish),
        _ => None,
    }
}

pub fn cook_time(raw: Block) -> f32 {
    if cookable(raw) == Some(Block::GrilledFish) {
        balance().fish_seconds
    } else {
        balance().roast_seconds
    }
}

pub fn capacity(fire: Block) -> f32 {
    if fire == Block::Campfire {
        balance().campfire_capacity
    } else {
        balance().capacity
    }
}

pub fn time_at(fire: Block, raw: Block) -> f32 {
    let speed = if fire == Block::Hearth {
        balance().hearth_speed
    } else {
        1.
    };
    cook_time(raw) / speed
}

pub fn fuel(item: Block) -> Option<f32> {
    balance()
        .fuel
        .iter()
        .find(|(b, _)| *b == item || (*b == Block::Planks && item.planks()))
        .map(|&(_, seconds)| seconds)
}

impl Pack {
    pub fn camp_craft(&mut self, id: usize) -> Result<Block, &'static str> {
        self.assemble(recipes().get(id).ok_or("error.recipe")?)
    }
    pub(crate) fn assemble(&mut self, recipe: &Recipe) -> Result<Block, &'static str> {
        let mut next = *self;
        for &(item, n) in &recipe.ingredients {
            if !next.consume(item, n) {
                return Err("error.materials");
            }
        }
        if next.insert(recipe.output, 1) != 0 {
            return Err("error.result_space");
        }
        *self = next;
        Ok(recipe.output)
    }

    /// Keep a single skin in the hand. A split stack needs space for the
    /// changed item. Commit only after its destination is known.
    fn swap_skin(&mut self, slot: usize, result: Block) -> bool {
        let mut next = *self;
        let Some(mut item) = next.remove(slot, 1) else {
            return false;
        };
        item.block = result;
        if next.get(slot).is_none() {
            next.set(slot, Some(item));
        } else if next.store_item(item) != 0 {
            return false;
        }
        *self = next;
        true
    }
}

impl Stats {
    pub fn use_skin(&mut self, at_water: bool) -> &'static str {
        match self.at(self.selected) {
            Some(Block::Waterskin) if !at_water => "water.aim",
            Some(Block::Waterskin) if !self.creative => {
                if self.pack.swap_skin(self.selected, Block::FullWaterskin) {
                    "camp.filled"
                } else {
                    "error.result_space"
                }
            }
            Some(Block::FullWaterskin) if !self.creative => {
                if self.needs.hydration >= super::Needs::FULL {
                    "water.full"
                } else if self.pack.swap_skin(self.selected, Block::Waterskin) {
                    self.drink()
                } else {
                    "error.result_space"
                }
            }
            _ => "water.aim",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meal {
    raw: Block,
    progress: f64,
}

#[derive(Default, Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hearth {
    fuel: f64,
    meal: Option<Meal>,
}

pub const MAX_ACTIVE: usize = 256;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(crate) enum Action {
    Add(Block),
    Take,
    Home,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Cold,
    Burning(u16),
    Cooking(u16, u16),
    Ready(Block),
    Paused,
}

impl Hearth {
    pub(super) fn valid(self) -> bool {
        // Fuel already bought in an older balance file may outlast the new capacity.
        (0.0..=3600.).contains(&self.fuel)
            && (self.lit() || self.occupied())
            && self
                .meal
                .is_none_or(|m| cookable(m.raw).is_some() && (0.0..=1.).contains(&m.progress))
    }

    pub fn occupied(self) -> bool {
        self.meal.is_some()
    }

    pub fn lit(self) -> bool {
        self.fuel > 0.
    }

    pub fn item(self) -> Option<Block> {
        let m = self.meal?;
        if m.progress >= 1. {
            cookable(m.raw)
        } else {
            Some(m.raw)
        }
    }

    pub fn seconds(self) -> u16 {
        self.fuel.ceil() as u16
    }

    pub fn fuel_fraction(self, kind: Block) -> f32 {
        (self.fuel as f32 / capacity(kind)).min(1.)
    }

    pub fn progress(self) -> f32 {
        self.meal.map_or(0., |meal| meal.progress as f32)
    }

    pub fn state(self, fire: Block) -> State {
        let seconds = self.fuel.ceil() as u16;
        match self.meal {
            Some(m) if m.progress >= 1. => State::Ready(cookable(m.raw).unwrap()),
            Some(m) if self.lit() => State::Cooking(
                ((1. - m.progress) * f64::from(time_at(fire, m.raw))).ceil() as u16,
                seconds,
            ),
            Some(_) => State::Paused,
            None if self.lit() => State::Burning(seconds),
            None => State::Cold,
        }
    }

    fn advance(&mut self, dt: f32, fire: Block) {
        let elapsed = self.fuel.min(f64::from(dt));
        if let Some(meal) = &mut self.meal
            && meal.progress < 1.
        {
            meal.progress += elapsed / f64::from(time_at(fire, meal.raw));
            // Finish a meal whose last fraction coincides with the last ember.
            if meal.progress >= 1. - 1e-8 {
                meal.progress = 1.;
            }
        }
        self.fuel -= elapsed;
    }

    fn interact(&mut self, stats: &mut Stats, clear: bool, fire: Block) -> &'static str {
        if matches!(self.state(fire), State::Ready(_)) {
            return self.take(stats);
        }
        self.add(stats, stats.selected, clear, fire)
    }

    fn take(&mut self, stats: &mut Stats) -> &'static str {
        let Some(food) = self.item() else {
            return "camp.empty";
        };
        if stats.pack.insert(food, 1) != 0 {
            return "error.result_space";
        }
        self.meal = None;
        if food.food() {
            "camp.collected"
        } else {
            "camp.returned"
        }
    }

    fn add(&mut self, stats: &mut Stats, slot: usize, clear: bool, fire: Block) -> &'static str {
        if !clear {
            return "camp.blocked";
        }
        if stats.creative {
            if self.lit() {
                self.fuel = 0.;
                return "camp.extinguished";
            }
            self.fuel = f64::from(capacity(fire));
            return "camp.lit";
        }
        let held = stats.at(slot);
        if let Some(seconds) = held.and_then(fuel) {
            if self.fuel + f64::from(seconds) > f64::from(capacity(fire)) {
                return "camp.fuel_limit";
            }
            stats.pack.remove(slot, 1);
            self.fuel += f64::from(seconds);
            return "camp.lit";
        }
        if !self.lit() {
            return "camp.need_fuel";
        }
        if self.occupied() {
            return "camp.busy";
        }
        let Some(raw) = held.filter(|&b| cookable(b).is_some()) else {
            return "camp.need_food";
        };
        stats.pack.remove(slot, 1);
        self.meal = Some(Meal { raw, progress: 0. });
        "camp.started"
    }
}

impl Session {
    fn advance_fires(&mut self, world: &crate::world::World, dt: f32) {
        self.hearths.retain(|&pos, fire| {
            let Some(kind) = world.block(pos).filter(|b| b.fire()) else {
                return false;
            };
            fire.advance(dt, kind);
            fire.lit() || fire.occupied()
        });
    }

    /// Sleeping only advances the sky, fuel and meals. No free healing,
    /// accelerated crop growth or simulation of hundreds of enemy turns.
    pub fn rest_by_fire(
        &mut self,
        world: &crate::world::World,
        hit: IVec3,
        solar: &mut crate::lighting::SolarTime,
    ) -> Option<&'static str> {
        let duration = solar.until_morning()?;
        let pos = world.settings.canonical(hit)?;
        let fire = self.hearths.get(&pos)?;
        if !fire.lit()
            || fire.occupied()
            || self.stats.at(self.stats.selected).is_some()
            || world.block(pos) != Some(Block::Hearth)
        {
            return None;
        }
        if !self.stats.creative && !self.stats.needs.rest(duration) {
            return Some("time.provisions");
        }
        self.stats.training.stamina = self.stats.max_stamina();
        self.stats.training.exhaustion = 0.;
        self.advance_fires(world, duration);
        solar.wake();
        Some("time.rested")
    }

    pub fn use_hearth(&mut self, world: &crate::world::World, hit: IVec3) -> &'static str {
        self.manage_fire(world, hit, None)
    }

    pub(crate) fn manage_fire(
        &mut self,
        world: &crate::world::World,
        hit: IVec3,
        action: Option<Action>,
    ) -> &'static str {
        let Some(pos) = world.settings.canonical(hit) else {
            return "camp.blocked";
        };
        let Some(kind) = world.block(pos).filter(|b| b.fire()) else {
            return "camp.blocked";
        };
        if let Some(Action::Home) = action {
            return self.navigation.toggle_home(world, pos);
        }
        if self.hearths.len() >= MAX_ACTIVE && !self.hearths.contains_key(&pos) {
            return "camp.limit";
        }
        let above = pos + IVec3::Y;
        let clear = above.y <= crate::world::MAX_Y
            && world.block(above).is_none()
            && !world.submerged(above.as_vec3() + 0.5);
        let hearth = self.hearths.entry(pos).or_default();
        let msg = match action {
            None => hearth.interact(&mut self.stats, clear, kind),
            Some(Action::Add(item)) => {
                match (0..self.stats.pack.capacity()).find(|&i| self.stats.at(i) == Some(item)) {
                    Some(slot) => hearth.add(&mut self.stats, slot, clear, kind),
                    None => "error.materials",
                }
            }
            Some(Action::Take) => hearth.take(&mut self.stats),
            Some(Action::Home) => unreachable!(),
        };
        if !hearth.lit() && !hearth.occupied() {
            self.hearths.remove(&pos);
        }
        msg
    }
}

pub fn tick(time: Res<Time>, world: Res<crate::world::World>, mut session: ResMut<Session>) {
    if !session.hearths.is_empty() {
        session.advance_fires(&world, time.delta_secs());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        pack::{SLOTS, Stack},
        world::Block::*,
    };

    fn hold(stats: &mut Stats, block: Block, count: u8) {
        stats.pack.set(
            stats.selected,
            Some(Stack {
                block,
                count,
                condition: None,
            }),
        );
    }

    fn full_pack() -> Stats {
        let mut stats = Stats::default();
        assert_eq!(stats.pack.insert(Dirt, (64 * SLOTS) as u32), 0);
        stats
    }

    #[test]
    fn actual_ingredients_and_full_backpack_do_not_lose_materials() {
        for hide in [
            BoarHide,
            DeerHide,
            ChamoisHide,
            Hide,
            FoxPelt,
            HarePelt,
            WolfPelt,
            BearHide,
        ] {
            let mut p = Pack::default();
            p.insert(hide, 1);
            let before = p;
            assert_eq!(p.camp_craft(1), Err("error.materials"));
            assert_eq!(p, before);
            p.insert(Rope, 1);
            assert_eq!(p.camp_craft(1), Ok(Waterskin));
            assert_eq!(p.count(hide), 0);
        }
        let mut s = full_pack();
        hold(&mut s, Pebble, 5);
        s.selected = 1;
        hold(&mut s, Stick, 4);
        let before = s.pack;
        assert_eq!(s.pack.camp_craft(0), Err("error.result_space"));
        assert_eq!(s.pack, before);
        s.pack.set(9, None);
        assert_eq!(s.pack.camp_craft(0), Ok(Campfire));
        assert_eq!(s.pack.count(Pebble), 3);
        assert_eq!(s.pack.count(Stick), 1);
        assert_eq!(s.pack.camp_craft(4), Err("error.materials"));
        assert_eq!(s.pack.count(Campfire), 1);
        hold(&mut s, Planks, 2);
        s.selected = 2;
        hold(&mut s, Bricks, 6);
        assert_eq!(s.pack.camp_craft(4), Ok(Block::Hearth));
        assert_eq!(s.pack.count(Campfire), 0);
        for id in [2, 3] {
            let mut p = Pack::default();
            p.insert(BirchLeaves, 1);
            p.insert(if id == 2 { Roast } else { GrilledFish }, 1);
            p.insert(if id == 2 { Raspberry } else { Blueberry }, 1);
            assert_eq!(p.camp_craft(id), Ok(TrailMeal));
        }
    }

    #[test]
    fn skins_require_water_and_preserve_both_slots_and_hydration() {
        let mut stats = full_pack();
        stats.selected = 3;
        hold(&mut stats, Waterskin, 2);
        let before = stats.pack;
        assert_eq!(stats.use_skin(false), "water.aim");
        assert_eq!(stats.use_skin(true), "error.result_space");
        assert_eq!(stats.pack, before);
        hold(&mut stats, Waterskin, 1);
        assert_eq!(stats.use_skin(true), "camp.filled");
        assert_eq!(stats.at(3), Some(FullWaterskin));
        assert_eq!(stats.use_skin(false), "water.full");
        stats.needs.hydration = 17.;
        hold(&mut stats, FullWaterskin, 2);
        let before = stats.pack;
        assert_eq!(stats.use_skin(false), "error.result_space");
        assert_eq!(stats.needs.hydration, 17.);
        assert_eq!(stats.pack, before);
        stats.pack.set(11, None);
        assert_eq!(stats.use_skin(false), "water.drank");
        assert_eq!(stats.pack.count(FullWaterskin), 1);
        assert_eq!(stats.pack.count(Waterskin), 1);
        assert_eq!(stats.needs.hydration, 62.);
        assert_eq!(stats.use_skin(false), "water.drank");
        assert_eq!(stats.at(3), Some(Waterskin));
        assert_eq!(stats.needs.hydration, 100.);
        assert_eq!(stats.pack.count(Waterskin), 2);
    }

    #[test]
    fn meals_have_distinct_values_and_do_not_heal_directly() {
        let mut stats = Stats { hp: 5, ..default() };
        for item in Block::ALL {
            assert_eq!(
                Stats::nutrition(item).is_some(),
                item.food() || item == FullWaterskin
            );
        }
        stats.needs.hydration = 50.;
        hold(&mut stats, Roast, 1);
        assert_eq!(stats.eat(), "camp.full");
        stats.needs.satiety = 10.;
        assert_eq!(stats.eat(), "camp.ate");
        assert_eq!(stats.needs.satiety, 48.);
        assert_eq!(stats.needs.hydration, 50.);
        hold(&mut stats, GrilledFish, 1);
        assert_eq!(stats.eat(), "camp.ate");
        assert_eq!(stats.needs.satiety, 78.);
        hold(&mut stats, TrailMeal, 1);
        assert_eq!(stats.eat(), "camp.ate");
        assert_eq!(
            (stats.needs.satiety, stats.needs.hydration, stats.hp),
            (100., 68., 5)
        );
        hold(&mut stats, RawPerch, 1);
        assert_eq!(stats.eat(), "crop.select");
        assert_eq!(stats.pack.count(RawPerch), 1);
    }

    #[test]
    fn each_species_cooks_once_and_can_wait_for_backpack_space() {
        for raw in [
            WolfMeat,
            BearMeat,
            FoxMeat,
            BoarMeat,
            HareMeat,
            ChamoisMeat,
            PheasantMeat,
            Venison,
            RawHerring,
            RawPerch,
        ] {
            let mut h = super::Hearth::default();
            let mut s = full_pack();
            hold(&mut s, raw, 2);
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.need_fuel");
            assert_eq!(s.pack.count(raw), 2);
            s.selected = 1;
            hold(&mut s, Stick, 5);
            assert_eq!(h.interact(&mut s, false, Campfire), "camp.blocked");
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.lit");
            assert_eq!(s.pack.count(Stick), 4);
            h.advance(29., Campfire);
            s.selected = 0;
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.started");
            assert_eq!(h.item(), Some(raw));
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.busy");
            h.advance(120., Campfire);
            assert_eq!(h.state(Campfire), State::Paused);
            assert!(h.valid());
            s.selected = 1;
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.lit");
            h.advance(cook_time(raw) - 0.9, Campfire);
            let food = cookable(raw).unwrap();
            assert_eq!(h.state(Campfire), State::Ready(food));
            h.advance(500., Campfire);
            assert_eq!(h.interact(&mut s, true, Campfire), "error.result_space");
            assert_eq!(h.item(), Some(food));
            s.pack.set(9, None);
            assert_eq!(h.interact(&mut s, true, Campfire), "camp.collected");
            assert!(!h.occupied());
            assert_eq!(s.pack.count(food), 1);
            assert_eq!(s.pack.count(raw), 1);
        }
    }

    #[test]
    fn fuel_covering_exactly_one_meal_works_at_high_frame_rates() {
        for fps in [30, 60, 144, 240] {
            let mut h = super::Hearth {
                fuel: f64::from(cook_time(FoxMeat)),
                meal: Some(Meal {
                    raw: FoxMeat,
                    progress: 0.,
                }),
            };
            for _ in 0..(fps * cook_time(FoxMeat) as usize + 1) {
                h.advance(1. / fps as f32, Campfire);
            }
            assert_eq!(h.state(Campfire), State::Ready(Roast));
            assert!(!h.lit());
        }
    }

    #[test]
    fn both_cook_the_same_dishes_but_the_upgrade_is_faster_and_holds_more_fuel() {
        assert!(capacity(Block::Hearth) > capacity(Campfire));
        for raw in [Venison, RawHerring] {
            let mut meal = super::Hearth {
                fuel: 60.,
                meal: Some(Meal { raw, progress: 0. }),
            };
            let mut basic = meal;
            let duration = time_at(Block::Hearth, raw);
            basic.advance(duration, Campfire);
            meal.advance(duration, Block::Hearth);
            assert_eq!(meal.item(), cookable(raw));
            assert_eq!(basic.item(), Some(raw));
            assert!(matches!(basic.state(Campfire), State::Cooking(..)));
            basic.advance(time_at(Campfire, raw) - duration, Campfire);
            assert_eq!(basic.item(), meal.item());
        }
    }

    #[test]
    fn invalid_timers_and_non_food_cannot_enter_saves() {
        let mut h = super::Hearth {
            fuel: 20.,
            meal: None,
        };
        assert!(h.valid());
        for v in [-1., f64::INFINITY, f64::NAN, 3601.] {
            assert!(
                !super::Hearth {
                    fuel: v,
                    meal: None
                }
                .valid()
            );
        }
        for (raw, progress) in [
            (RawPerch, -0.5),
            (RawPerch, 1.01),
            (FoxMeat, f64::NAN),
            (Dirt, 0.),
            (IronHelm, 1.),
            (GrilledFish, 0.),
        ] {
            h.meal = Some(Meal { raw, progress });
            assert!(!h.valid());
        }
    }
}
