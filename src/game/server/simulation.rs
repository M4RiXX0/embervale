//! A headless Bevy schedule per pawn keeps cooldowns, click edges and mining
//! history independent. Shared state is lent to one schedule at a time.
use super::*;
use crate::{
    controls::{ACTIONS, Controls},
    interaction, life, lighting, loot, player,
    target::Aim,
};
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub sequence: u64,
    pub language: Option<crate::i18n::Language>,
    pub active: bool,
    pub respawn: bool,
    pub free: bool,
    pub motion: Vec2,
    pub scroll: f32,
    pub held: u32,
    pub taps: u32,
    pub belt: Option<usize>,
    pub mouse: u8,
    pub clicks: u8,
    pub ctrl: bool,
    pub orders: Vec<crate::game::inventory::Order>,
}
impl Input {
    pub fn merge(&mut self, mut newer: Self) {
        if !newer.active || !newer.free {
            newer.motion = Vec2::ZERO;
        }
        if !self.active || !self.free {
            self.motion = Vec2::ZERO;
        }
        newer.taps |= self.taps;
        newer.respawn |= self.respawn;
        newer.clicks |= self.clicks;
        newer.motion += self.motion;
        newer.scroll += self.scroll;
        newer.belt = newer.belt.or(self.belt);
        self.orders.append(&mut newer.orders);
        newer.orders = std::mem::take(&mut self.orders);
        *self = newer;
    }
    pub fn valid(&self) -> bool {
        self.motion.is_finite()
            && self.motion.abs().max_element() <= 100000.
            && self.scroll.is_finite()
            && self.belt.is_none_or(|i| i < DIGITS.len())
            && self.orders.len() <= 16
    }
    fn install(&mut self, ecs: &mut bevy::prelude::World, primary: bool) {
        let mut keys = ButtonInput::default();
        for (i, (_, _, key)) in ACTIONS.iter().enumerate() {
            if self.held & (1 << i) != 0 || self.taps & (1 << i) != 0 {
                keys.press(*key);
                if self.taps & (1 << i) == 0 {
                    keys.clear_just_pressed(*key);
                }
                if self.held & (1 << i) == 0 {
                    keys.release(*key);
                }
            }
        }
        if let Some(i) = self.belt.take() {
            keys.press(DIGITS[i]);
        }
        let mut mouse = ButtonInput::default();
        for (i, b) in [MouseButton::Left, MouseButton::Right, MouseButton::Middle]
            .into_iter()
            .enumerate()
        {
            if (self.mouse | self.clicks) & (1 << i) != 0 {
                mouse.press(b);
                if self.clicks & (1 << i) == 0 {
                    mouse.clear_just_pressed(b);
                }
            }
        }
        ecs.insert_resource(keys);
        ecs.insert_resource(mouse);
        ecs.insert_resource(AccumulatedMouseMotion {
            delta: std::mem::take(&mut self.motion),
        });
        ecs.insert_resource(AccumulatedMouseScroll {
            delta: Vec2::Y * std::mem::take(&mut self.scroll),
            ..default()
        });
        ecs.insert_resource(Mode {
            primary,
            active: self.active,
            free: self.free,
            ctrl: self.ctrl,
        });
        self.taps = 0;
        self.clicks = 0;
    }
}
#[derive(Resource)]
pub struct Mode {
    pub primary: bool,
    active: bool,
    free: bool,
    pub ctrl: bool,
}
#[derive(Resource, Default)]
pub struct Nearby(pub Vec<Observer>);
#[derive(Clone, Copy)]
pub struct Observer {
    pub tf: Transform,
    pub quiet: bool,
    pub lowering: f32,
}
impl Observer {
    pub fn new(tf: Transform, player: &Player) -> Self {
        Self {
            tf,
            quiet: player.crouched,
            lowering: player.lowering(),
        }
    }
}
impl Nearby {
    pub fn overlaps(&self, settings: Settings, p: IVec3, b: Block) -> bool {
        self.0.iter().any(|other| {
            let mut d = other.tf.translation - p.as_vec3();
            settings.cross(&mut d);
            player::body_at(d, other.lowering)
                .overlaps(crate::world::Hitbox::placed(IVec3::ZERO, b))
        })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Open {
    Chest(IVec3),
    Fire(IVec3, Block),
    Station(workshop::Station),
}
#[derive(Resource, Default)]
pub struct Response(pub Option<Open>);

pub struct Pawn {
    primary: bool,
    ecs: bevy::prelude::World,
    schedule: Schedule,
    entity: Entity,
    pub input: Input,
    pub aim: Aim,
    pub open: Option<Open>,
    pub feedback: Vec<crate::impact::Feedback>,
}
impl Pawn {
    pub fn new(primary: bool, locale: Locale) -> Self {
        let mut ecs = bevy::prelude::World::new();
        ecs.insert_resource(locale);
        ecs.init_resource::<Controls>();
        ecs.init_resource::<Time>();
        ecs.init_resource::<Messages<crate::impact::Feedback>>();
        ecs.init_resource::<Response>();
        let entity = ecs.spawn((Player::default(), Transform::default())).id();
        let mut schedule = Schedule::default();
        schedule.set_executor_kind(bevy::ecs::schedule::ExecutorKind::SingleThreaded);

        let alive = |s: Res<Session>| s.present();
        let free = |m: Res<Mode>, s: Res<Session>| m.active && m.free && s.present();
        schedule.add_systems(
            (
                player::look.run_if(free),
                lighting::update.run_if(move || primary),
                life::population.run_if(move || primary),
                life::tick.run_if(alive),
                camp::tick.run_if(move || primary),
                interaction::grow_trees.run_if(move || primary),
                player::movement.run_if(alive),
                interaction::edit_blocks.run_if(free),
                loot::simulate,
            )
                .chain(),
        );

        Self {
            ecs,
            primary,
            schedule,
            entity,
            input: default(),
            aim: default(),
            open: None,
            feedback: default(),
        }
    }
    pub fn language(&self) -> &Locale {
        self.ecs.resource()
    }
    pub fn locale(&mut self, locale: &Locale) {
        if self.ecs.resource::<Locale>().language != locale.language {
            self.ecs.insert_resource(locale.clone());
        }
    }
    pub fn orders(&mut self, frame: &mut Frame<'_>) {
        for order in std::mem::take(&mut self.input.orders) {
            order.apply(frame.session, frame.world, frame.tf, self.language());
        }
    }
    pub fn tick(&mut self, frame: &mut Frame<'_>, nearby: Nearby) {
        if let Some(language) = self.input.language.take()
            && self.language().language != language
        {
            self.ecs.insert_resource(Locale::cached(language));
        }
        frame.session.returning = (frame.session.returning - frame.time.delta_secs()).max(0.);
        if frame.session.present() {
            self.orders(frame);
        } else {
            if self.input.respawn && frame.session.death.take().is_some() {
                frame.tf.translation = frame.session.navigation.respawn(frame.world);
                frame.session.returning = RETURN_TIME;
                frame.session.notify("play.respawn");
            }
            // Do not apply a click, a held key or an inventory command sent
            // before a fatal hit, including on the return frame.
            self.input.active = false;
        }
        self.input.respawn = false;
        let ecs = &mut self.ecs;
        let s = &mut *frame.session;
        if !self.input.active {
            self.input = Input {
                sequence: self.input.sequence,
                ..default()
            };
            s.mining = None;
        }

        self.input.install(ecs, self.primary);
        ecs.insert_resource(nearby);
        // Only count simulation ticks for cooldowns, including on a headless server.
        ecs.resource_mut::<Time>().advance_by(frame.time.delta());
        ecs.insert_resource(std::mem::take(s));
        ecs.insert_resource(std::mem::take(frame.world));
        ecs.insert_resource(std::mem::take(frame.sun));
        ecs.insert_resource(std::mem::take(&mut self.aim));
        ecs.entity_mut(self.entity)
            .insert((*frame.tf, frame.player.clone()));
        self.schedule.run(ecs);
        *frame.tf = *ecs.get::<Transform>(self.entity).unwrap();
        *frame.player = ecs.get::<Player>(self.entity).unwrap().clone();
        *frame.world = ecs.remove_resource().unwrap();
        *frame.sun = ecs.remove_resource().unwrap();
        *s = ecs.remove_resource().unwrap();
        self.aim = ecs.remove_resource().unwrap();
        if let Some(open) = ecs.resource_mut::<Response>().0.take() {
            self.open = Some(open);
        }
        self.feedback.extend(
            ecs.resource_mut::<Messages<crate::impact::Feedback>>()
                .drain(),
        );
        if !s.present() {
            self.open = None;
            self.aim = default();
        }
        if s.damage != 0 {
            self.feedback
                .push(crate::impact::Feedback::Hurt(std::mem::take(&mut s.damage)));
        }
        self.feedback.truncate(512);
    }
}
pub struct Frame<'a> {
    pub session: &'a mut Session,
    pub world: &'a mut World,
    pub sun: &'a mut SolarTime,
    pub tf: &'a mut Transform,
    pub player: &'a mut Player,
    pub time: &'a Time,
}
