//! Player state and session lifecycle. File format concerns belong to save.
pub mod camp;
mod gear;
pub mod workshop;
pub use gear::{Gear, Layer};
pub mod exploration;
pub mod inventory;
pub mod navigation;
mod needs;
mod progression;
pub use needs::Needs;
mod training;
pub use training::{Discipline, Training};
mod save;
pub mod server;
use crate::pack::Chest;
use crate::{
    lighting::SolarTime,
    player::Player,
    world::{Block, CHUNK, Settings, World},
};
use crate::{
    loot::DropItem,
    pack::{LIMIT, Pack, SLOTS, Stack, WIDTH},
};
use bevy::{
    prelude::*,
    window::{CursorOptions, WindowCloseRequested},
};
use save::Save;
use serde::{Deserialize, Serialize};
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stats {
    pub pack: Pack,
    pub training: Training,
    #[serde(default)]
    pub needs: Needs,
    // Derived from the world on load. The original generator lacks food and water.
    #[serde(skip)]
    pub legacy_terrain: bool,
    pub spell: crate::magic::Spell,
    #[serde(skip)]
    pub sprinting: bool,
    pub drops: Vec<DropItem>,
    pub gear: Gear,
    pub guard: u16,
    pub creative: bool,
    pub hp: u32,
    pub race: crate::avatar::Race,
    pub xp: u64,
    pub crops: Vec<crate::life::Crop>,
    pub mana: Mana,
    pub selected: usize,
    pub seed: u32,
}
#[derive(Deserialize)]
pub struct ToolDefinition {
    pub item: Block,
    pub key: String,
    pub head: Block,
    basic_damage: u8,
    damage: u8,
    swing_seconds: f32,
}

impl ToolDefinition {
    pub fn ingredients(&self, basic: bool) -> [(Block, u8); 3] {
        [
            (if basic { Block::Flint } else { self.head }, 1),
            (Block::Stick, 1),
            (Block::Rope, 1),
        ]
    }
}

#[derive(Deserialize)]
struct ToolCatalog {
    basic_durability: u8,
    durability: u8,
    tools: Vec<ToolDefinition>,
}

fn tool_catalog() -> &'static ToolCatalog {
    use std::sync::OnceLock;
    static CATALOG: OnceLock<ToolCatalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let catalog: ToolCatalog = crate::data::load_ron("tools.ron")
            .unwrap_or_else(|error| panic!("Nie można wczytać definicji narzędzi: {error}"));
        assert!(
            catalog.tools.len() == Block::EQUIPMENT_COUNT
                && catalog.basic_durability > 0
                && catalog.durability >= catalog.basic_durability
                && catalog.tools.iter().all(|tool| !tool.key.is_empty()
                    && tool.head.stackable()
                    && (1..=100).contains(&tool.basic_damage)
                    && (tool.basic_damage..=100).contains(&tool.damage)
                    && (0.1..=3.).contains(&tool.swing_seconds))
                && catalog.tools.iter().enumerate().all(|(index, tool)| {
                    tool.item.tool_index() == Some(index)
                        && catalog.tools[..index]
                            .iter()
                            .all(|previous| previous.head != tool.head)
                }),
            "Nieprawidłowy katalog narzędzi"
        );
        catalog
    })
}

pub fn tools() -> &'static [ToolDefinition] {
    &tool_catalog().tools
}

pub fn tool(index: usize) -> &'static ToolDefinition {
    tools().get(index).expect("Nieprawidłowy indeks narzędzia")
}

pub fn tool_count() -> usize {
    tools().len()
}

pub fn max_tool_durability(basic: bool) -> u8 {
    if basic {
        tool_catalog().basic_durability
    } else {
        tool_catalog().durability
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Mana(pub f32);
impl Default for Mana {
    fn default() -> Self {
        Self(crate::avatar::Race::Human.pools(1).mp as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Attack {
    pub damage: u8,
    pub seconds: f32,
}

impl Stats {
    pub(super) fn valid_character(&self) -> bool {
        let pools = self.pools();
        self.spell.level() <= self.level()
            && self.valid_training()
            && self.needs.valid()
            && self.pack.valid()
            && self.gear.valid()
            && self.guard < 100
            && self.selected < DIGITS.len()
            && (1..=pools.hp).contains(&self.hp)
            && (0.0..=pools.mp as f32).contains(&self.mana.0)
    }
    // All item previews and the actual strike use the same bonuses and timings.
    pub fn attack(&self, weapon: Option<(usize, bool)>) -> Attack {
        let (base, seconds) = weapon.map_or((1, 0.4), |(i, basic)| {
            let t = tool(i);
            (
                if basic { t.basic_damage } else { t.damage },
                t.swing_seconds,
            )
        });
        let haste = self.attribute(1) * 2 + self.rank(Discipline::Combat);
        Attack {
            damage: base + self.attribute(0) as u8 + u8::from(self.training.talent == Some(2)),
            seconds: seconds / (1. + haste as f32 / 100.),
        }
    }

    pub fn held(&self) -> Option<(usize, crate::pack::Condition)> {
        let item = self.pack.get(self.selected)?;
        Some((item.block.tool_index()?, item.condition?))
    }
    pub fn uses(&self, i: usize) -> u8 {
        self.held()
            .filter(|(k, _)| *k == i)
            .map_or(0, |(_, c)| c.left)
    }
    pub fn wear(&mut self, i: usize) {
        let Some((kind, mut c)) = self.held() else {
            return;
        };
        if i != kind || self.creative {
            return;
        }
        c.left -= 1;
        self.pack.set(
            self.selected,
            (c.left > 0).then_some(Stack::tool(i, c.basic, c.left)),
        );
    }
    /// Preview and commit use the same material checks without cloning drops or crops.
    pub fn forge_pack(&self, i: usize, basic: bool) -> Result<Pack, &'static str> {
        let Some(definition) = tools().get(i) else {
            return Err("error.head");
        };
        let mut next = self.pack;
        for (part, amount) in definition.ingredients(basic) {
            if !next.consume(part, amount) {
                return Err(match part {
                    Block::Stick | Block::Rope => "error.stick_rope",
                    Block::Flint => "error.flint",
                    _ => "error.head",
                });
            }
        }
        if next.store_item(Stack::tool(i, basic, max_tool_durability(basic))) != 0 {
            return Err("error.result_space");
        }
        Ok(next)
    }
    pub fn forge(&mut self, i: usize, basic: bool) -> Result<(), &'static str> {
        self.pack = self.forge_pack(i, basic)?;

        Ok(())
    }
    pub fn required(b: Block) -> Option<usize> {
        match b {
            b if b.rock()
                || matches!(
                    b,
                    Block::Sandstone | Block::Bricks | Block::Hearth | Block::Armorer
                ) =>
            {
                Some(0)
            }
            b if b.log()
                || b.fallen()
                || matches!(b, Block::Planks | Block::Chest | Block::ToolBench) =>
            {
                Some(1)
            }
            Block::Bush | Block::RaspberryBush | Block::BlueberryBush => Some(4),
            _ => None,
        }
    }
    pub fn tool(&self, b: Block) -> Option<usize> {
        let i = match b {
            Block::Grass | Block::Dirt | Block::Sand | Block::Snow => 2,
            b if b.leaf() && self.uses(3) > 0 => 3,
            b if b.leaf() => 4,
            _ => Self::required(b)?,
        };
        (self.uses(i) > 0).then_some(i)
    }
    pub fn mining_drop(&self, world: &World, p: IVec3, block: Block) -> Block {
        if block == Block::Grass && self.tool(block) != Some(2) {
            Block::Dirt
        } else if block == Block::Pebble && self.legacy_terrain && p.z.rem_euclid(2) == 1 {
            // The original v18 generator predates flint. Keep its terrain
            // untouched and expose flint in half the loose stones instead.
            Block::Flint
        } else {
            world.single_drop(p, block)
        }
    }
    pub fn can_mine(&self, b: Block) -> bool {
        if self.creative || b == Block::Bedrock {
            return b != Block::Bedrock;
        }
        if Self::required(b).is_some() {
            return self.tool(b).is_some();
        }
        !b.gather() || self.held().is_none()
    }
    pub fn at(&self, i: usize) -> Option<Block> {
        self.pack.get(i).map(|s| s.block)
    }
    pub fn init_hotbar(&mut self) {
        if self.creative {
            for block in [
                Block::Grass,
                Block::Dirt,
                Block::Stone,
                Block::Wood,
                Block::Leaves,
                Block::Planks,
                Block::Bricks,
            ] {
                self.pack.insert(block, LIMIT.into());
            }
        }
    }
    pub fn pick(&mut self, b: Block) {
        if !b.catalog() {
            return;
        }
        if let Some(i) = (0..SLOTS).find(|&i| self.at(i) == Some(b)) {
            if i < WIDTH {
                self.selected = i;
            } else {
                let n = self.pack.get(i).unwrap().count;
                self.pack.transfer(i, self.selected, n);
            }
        } else if self.creative {
            self.pack.set(
                self.selected,
                Some(Stack {
                    condition: None,
                    block: b,
                    count: LIMIT,
                }),
            );
        }
    }
    pub fn mode_key(&self) -> &'static str {
        if self.creative {
            "mode.creative"
        } else {
            "mode.survival"
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Death {
    Fall,
    Attack,
    Void,
}

/// Time allowed to finish the return animation before wildlife can hit again.
pub const RETURN_TIME: f32 = 1.65;

#[derive(Resource, Default)]
pub struct Session {
    pub paused: bool,
    /// Dedicated worlds keep the owner's save data but never simulate their body.
    pub unattended: bool,
    pub death: Option<Death>,
    pub returning: f32,
    pub damage: u32,
    pub shared: bool,
    pub remote: bool,
    pub guests: std::collections::BTreeMap<u64, server::Profile>,
    pub title: String,
    pub file: std::path::PathBuf,
    pub chests: std::collections::HashMap<IVec3, Chest>,
    pub hearths: std::collections::HashMap<IVec3, camp::Hearth>,
    pub navigation: navigation::Navigation,
    pub exploration: exploration::Exploration,
    pub pending_save: Option<bevy::tasks::Task<std::io::Result<()>>>,
    pub settings: Settings,
    pub chunks: bool,

    pub stats: Stats,
    pub slot: usize,
    pub menu: bool,
    pub message: crate::i18n::Message,
    pub notice: f32,
    pub elapsed: f32,
    pub mining: Option<(IVec3, f32)>,
    pub encounter: crate::life::Encounter,
}
impl Session {
    pub fn present(&self) -> bool {
        !self.unattended && self.death.is_none()
    }

    pub fn hit(&mut self, amount: u8) {
        let hp = self.stats.hp;
        self.stats.take_damage(amount);
        self.damage += hp - self.stats.hp;
    }

    pub fn size(&self) -> i32 {
        self.settings.radius / if self.chunks { CHUNK } else { 1 }
    }
    pub fn notify(&mut self, msg: impl Into<crate::i18n::Message>) {
        self.message = msg.into();
        self.notice = 3.;
    }
}
pub fn playing(
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    menu: Res<crate::menu::Menu>,
) -> bool {
    !session.menu && session.death.is_none() && !cursor.visible && !menu.wait_release
}
pub const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

#[allow(clippy::too_many_arguments)]
pub fn manage(
    mut client: ResMut<crate::client::Client>,
    mut server: Option<ResMut<server::Server>>,
    locale: Res<crate::i18n::Locale>,
    mut s: ResMut<Session>,
    mut world: ResMut<World>,
    mut camera: Single<(Entity, &mut Transform, &mut Player)>,
    mut commands: Commands,
    flat: Query<Entity, With<Camera2d>>,
    mut menu: ResMut<crate::menu::Menu>,
    mut sun: ResMut<SolarTime>,
    keys: Res<ButtonInput<KeyCode>>,
    controls: Res<crate::controls::Controls>,
    time: Res<Time>,
    mut cursor: Single<&mut CursorOptions>,
    mut close: MessageReader<WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    let closing = close.read().count() != 0;
    if closing && (s.menu || s.slot == 0) {
        exit.write(AppExit::Success);
        return;
    }
    if s.slot == 0 {
        return;
    } // isolated smoke test
    let (entity, tf, player) = &mut *camera;
    s.notice -= time.delta_secs();
    if s.notice <= 0. {
        s.message.clear();
    }
    if s.menu {
        if std::mem::take(&mut client.ready) {
            s.remote = true;
            s.shared = false;
            s.file.clear();
            s.guests.clear();
            menu.connecting = false;
        } else {
            let Some(create) = menu.launch.take() else {
                return;
            };
            let mut frame = server::Frame {
                session: &mut s,
                tf,
                player,
                world: &mut world,
                sun: &mut sun,
                time: &time,
            };
            let Some(server) = server::Server::open(&mut frame, create, menu.look, &locale) else {
                return;
            };
            commands.insert_resource(server);
        }
        s.exploration
            .visit(world.settings, tf.translation.floor().as_ivec3().xz());
        tf.rotation = player.rotation();
        for id in &flat {
            commands.entity(id).despawn();
        }
        commands.entity(*entity).with_child(crate::view::camera());
        menu.loading();
        s.message.clear();
        s.menu = false;
        s.elapsed = 0.;
        s.mining = None;
    } else {
        if cursor.visible {
            s.mining = None;
        }
        let back = std::mem::take(&mut menu.leave);
        let bind_failed = server
            .as_mut()
            .is_some_and(|server| std::mem::take(&mut server.bind_failed));
        let save = std::mem::take(&mut menu.save) || bind_failed;
        let manual = back
            || save
            || (!cursor.visible && controls.tap(&keys, crate::controls::CommandKey::Save))
            || closing;
        let done = if s.remote {
            back || closing
        } else if let Some(server) = &server {
            server.checkpoint(
                &mut server::Frame {
                    session: &mut s,
                    tf,
                    player,
                    world: &mut world,
                    sun: &mut sun,
                    time: &time,
                },
                manual,
            )
        } else {
            false
        };
        if done {
            if bind_failed {
                s.notify("lan.bind");
            }
            if closing {
                exit.write(AppExit::Success);
                return;
            }
            if !back {
                return;
            }
            let lost = client.lost;
            *client = default();
            commands.remove_resource::<server::Server>();
            cursor.visible = true;
            cursor.grab_mode = bevy::window::CursorGrabMode::None;
            s.menu = true;
            s.remote = false;
            s.shared = false;
            s.death = None;
            s.returning = 0.;
            s.paused = false;
            s.message.clear();
            if lost {
                s.notify("lan.lost");
            }
            *world = World::default();
            commands.entity(*entity).despawn();
            commands.spawn((Transform::default(), Player::default()));
            commands.spawn(Camera2d);
            *menu = crate::menu::Menu::start();
        }
    }
}

#[cfg(test)]
mod tests;
