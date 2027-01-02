//! Menu state, navigation and shared widgets. Page builders live in child modules.
mod death;
mod input;
pub use death::life_screen;
mod render;
mod settings;
mod widgets;
use crate::i18n::{Language, Locale};
use crate::{
    ChunkEntities,
    controls::{ACTIONS, CommandKey, Controls},
    game::{
        Session,
        workshop::{Job, Station},
    },
    graphics::{Antialiasing, CloudDetail, Graphics, Screen, ShaderStyle},
    library::{self, Entry, PAGE},
    world::Block,
    world::{CHUNK, MAX_RADIUS},
};
use bevy::window::{CursorGrabMode, CursorOptions};
use bevy::{prelude::*, ui::FocusPolicy};
pub use input::input;
pub use render::{progress, render};
pub(crate) use widgets::Select;
mod editor;
mod inventory;
use crate::avatar::{Look, Race};
use crate::game::inventory::Order;
mod worlds;
pub use inventory::{Icons, drag_icon, hotbar, show_tooltip, update_meters, validate_inventory};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Home,
    Editor,
    Multiplayer,
    Worlds,
    Rename,
    Confirm,
    Create,
    Help,
    Inventory,
    Graphics,
    Settings,
    Pause,
    Death,
    Loading,
    Play,
    Map,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum GraphicsTab {
    #[default]
    Display,
    World,
    Shadows,
    Sky,
    Nature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorkPage {
    Materials,
    Basic,
    Camp,
    Benches,
    Storage,
    Components,
    Stone,
    Clothing,
    WoodenArmor,
    LeatherArmor,
    IronArmor,
}
impl WorkPage {
    pub fn first(station: Option<Station>) -> Self {
        match station {
            None => Self::Materials,
            Some(Station::Tools) => Self::Components,
            Some(Station::Armor) => Self::Clothing,
        }
    }
    fn station(self) -> Option<Station> {
        match self {
            Self::Materials | Self::Basic | Self::Camp | Self::Benches | Self::Storage => None,
            Self::Components | Self::Stone => Some(Station::Tools),
            Self::Clothing | Self::WoodenArmor | Self::LeatherArmor | Self::IronArmor => {
                Some(Station::Armor)
            }
        }
    }
}

#[derive(Resource, Default)]
pub struct Menu {
    pub(crate) respawn: bool,
    pub(crate) requests: Vec<Order>,
    pub(crate) servers: Vec<(std::net::SocketAddr, String)>,
    pub(crate) join: Option<std::net::SocketAddr>,
    pub(crate) connecting: bool,
    pub(crate) players: usize,
    pub(crate) select: Option<Select>,
    help_from: Page,
    sliding: Option<&'static str>,
    entries: Vec<Entry>,
    index: usize,
    trash: bool,
    pub(crate) name: String,
    editing: bool,
    revision: u64,
    selected: usize,
    pub(super) chest: Option<IVec3>,
    pub(super) fire: Option<(IVec3, Block)>,
    pub(super) page: Page,
    pub(super) look: Look,
    pub(super) preview: Look,
    pub(super) angle: f32,
    pub(crate) hide_outfit: bool,
    draft: Option<String>,
    pub(super) pending: Graphics,
    pub(super) graphics_tab: GraphicsTab,
    sizes: Vec<(u32, u32)>,
    keys: Controls,
    capture: Option<CommandKey>,
    pub(super) training: bool,
    pub(super) workshop: Option<WorkPage>,
    pub(super) station: Option<Station>,
    picked: Option<inventory::Pick>,
    drag: Option<((Block, bool), Vec2)>,
    pub hide_hud: bool,
    pub perspective: crate::view::Perspective,
    pub map_zoom: crate::minimap::route::Zoom,
    pub wait_release: bool,
    pub leave: bool,
    pub save: bool,
    pub launch: Option<bool>,
}
#[derive(Component)]
pub(super) struct Root;
#[derive(Component, Clone, Copy)]
#[cfg_attr(debug_assertions, derive(PartialEq))]
pub(super) enum Action {
    Expand(Select),
    Dismiss,
    Open(Page),
    Back(Page),
    SetLanguage(Language),
    Race(Race),
    Sex(crate::avatar::Sex),
    Swatch(usize, usize),
    Feature(usize, i32),
    ToggleOutfit,
    Turn(f32),
    SaveLook,
    Share(bool),
    Join(std::net::SocketAddr),
    Slot(usize),
    New,
    Name,
    Rename(usize),
    Remove(usize),
    Restore(usize),
    Confirm,
    SaveName,
    Trash(bool),
    RefreshWorlds,
    Next(bool),
    Exit,
    Resume,
    Respawn,
    Save,
    Leave,
    GraphicsPage(GraphicsTab),
    Distance(i32),
    AntiAlias(Antialiasing),
    ShadowDistance(i32),
    ShadowSize(i32),
    CloudQuality(CloudDetail),
    CloudHeight(i32),
    CloudSpeed(i32),
    CloudShadows(bool),
    PlantShadows(bool),
    PlantDistance(i32),
    WindStrength(i32),
    GroundCover(bool),
    Fov(i32),
    HudSize(i32),
    CameraMotion(i32),
    Adaptive(bool),
    FpsLimit(i32),
    Shadows(bool),
    Quality(bool),
    LightFx(bool),
    Clouds(bool),
    CloudCoverage(i32),
    Bloom(bool),
    Fog(bool),
    ShaderStyle(ShaderStyle),
    Bind(CommandKey),
    DefaultKeys,
    SaveKeys,
    Pick(Block),
    Belt(usize),
    Make(Job),
    Fire(crate::game::camp::Action),
    Sort,
    SortChest,
    Store(bool),
    Workshop(Option<WorkPage>),
    Training,
    Invest(usize),
    Talent(u8),
    Vsync(bool),
    ScreenMode(Screen),
    Resolution((u32, u32)),
    Apply,
    Reset,
    Mode(bool),
    Wrap(bool),
    Unit(bool),
    Step(i32),
    Edit,
    Create,
}
#[derive(Component)]
pub(super) struct Accent(bool);

fn factor(chunks: bool) -> i32 {
    if chunks { CHUNK } else { 1 }
}
fn radius(input: &str, chunks: bool) -> Option<i32> {
    let value = input.parse::<i32>().ok()?.checked_mul(factor(chunks))?;
    (CHUNK..=MAX_RADIUS).contains(&value).then_some(value)
}
fn skin(assets: &AssetServer, path: &'static str, corner: f32) -> ImageNode {
    ImageNode {
        image: assets.load(path),
        image_mode: bevy::ui::widget::NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(corner),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 1.,
        }),
        ..default()
    }
}

fn frame() -> impl Bundle {
    (
        BackgroundColor(crate::theme::PANEL),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            Color::srgb_u8(27, 42, 60).into(),
            crate::theme::PANEL.into(),
        ])),
        BorderColor::all(Color::srgb_u8(71, 94, 116)),
        BorderRadius::all(px(16)),
        BoxShadow::new(Color::BLACK.with_alpha(0.45), px(0), px(10), px(2), px(28)),
    )
}

pub(crate) fn bevel(assets: &AssetServer) -> ImageNode {
    skin(assets, "ui/menu/bevel.png", 9.)
}

fn paint(accent: bool, hover: bool) -> Color {
    match (accent, hover) {
        (true, true) => Color::srgb_u8(25, 117, 124),
        (true, false) => Color::srgb_u8(19, 84, 95),
        (false, true) => Color::srgb_u8(53, 78, 100),
        (false, false) => crate::theme::STEEL,
    }
}
use crate::theme::{CREAM, GOLD};
fn edge(accent: bool, hover: bool) -> BorderColor {
    BorderColor::all(if hover {
        GOLD
    } else if accent {
        crate::theme::FOCUS
    } else {
        crate::theme::LINE
    })
}

impl Menu {
    pub(crate) fn set_preview_sizes(&mut self) {
        self.sizes = self.pending.screen.choices(None);
    }
    pub(crate) fn requests_pause(&self) -> bool {
        // Settings, controls and graphics opened from Pause keep it paused.
        !matches!(
            self.page,
            Page::Play | Page::Inventory | Page::Map | Page::Death
        )
    }
    fn open_inventory(&mut self, cursor: &mut CursorOptions) {
        self.select = None;
        self.chest = None;
        self.fire = None;
        self.station = None;
        self.page = Page::Inventory;
        self.picked = None;
        self.drag = None;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
    pub fn open_station(&mut self, station: Station, cursor: &mut CursorOptions) {
        self.open_inventory(cursor);
        self.station = Some(station);
        self.workshop = Some(WorkPage::first(self.station));
        self.training = false;
    }
    pub fn open_fire(&mut self, pos: IVec3, kind: Block, cursor: &mut CursorOptions) {
        self.open_inventory(cursor);
        self.fire = Some((pos, kind));
    }
    pub fn open_chest(&mut self, pos: IVec3, cursor: &mut CursorOptions) {
        self.open_inventory(cursor);
        self.chest = Some(pos);
    }
    pub(crate) fn clamp_servers(&mut self) {
        self.index = self.index.min(self.servers.len().saturating_sub(1) / 6);
    }
    pub fn loading(&mut self) {
        self.select = None;
        self.chest = None;
        self.fire = None;
        self.workshop = None;
        self.training = false;
        self.station = None;
        self.page = Page::Loading;
    }
    fn resume(&mut self, cursor: &mut CursorOptions, mouse: &ButtonInput<MouseButton>) {
        self.select = None;
        self.chest = None;
        self.fire = None;
        if self.station.take().is_some() {
            self.workshop = None;
        }
        self.picked = None;
        self.drag = None;
        self.page = Page::Play;
        self.wait_release = mouse.get_pressed().next().is_some();
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}
struct Style<'a> {
    locale: &'a Locale,
    assets: &'a AssetServer,
    font: Handle<Font>,
    portrait_image: Handle<Image>,
    select: Option<Select>,
}
impl Style<'_> {
    fn heading(&self, parent: &mut ChildSpawnerCommands, title: impl Into<String>, color: Color) {
        parent
            .spawn(Node {
                height: px(56),
                align_items: AlignItems::Center,
                margin: UiRect::bottom(px(4)),
                ..default()
            })
            .with_children(|p| self.text(p, title, 28., color));
    }
    fn text(
        &self,
        parent: &mut ChildSpawnerCommands,
        label: impl Into<String>,
        size: f32,
        color: Color,
    ) {
        parent.spawn((
            Text::new(label.into()),
            TextFont {
                font: self.font.clone(),
                font_size: size,
                ..default()
            },
            TextColor(color),
            TextShadow {
                offset: Vec2::Y,
                color: Color::BLACK.with_alpha(0.75),
            },
            FocusPolicy::Pass,
        ));
    }
    fn image(&self, parent: &mut ChildSpawnerCommands, name: &str, w: f32, h: f32) {
        parent.spawn((
            ImageNode::new(self.assets.load(format!("ui/menu/{name}.png"))),
            Node {
                width: px(w),
                height: px(h),
                ..default()
            },
            FocusPolicy::Pass,
        ));
    }
    fn button(
        &self,
        parent: &mut ChildSpawnerCommands,
        label: &str,
        a: Action,
        accent: bool,
        w: f32,
    ) {
        let symbol = match label {
            "<" => Some("prev"),
            ">" => Some("next"),
            "−" => Some("decrease"),
            "+" => Some("increase"),
            _ => None,
        };
        let icon = match a {
            Action::Open(Page::Editor) => Some("pencil"),
            Action::Open(Page::Graphics) => Some("monitor"),
            Action::Open(Page::Settings) => Some("gear"),
            Action::Resume if w > 300. => Some("play"),
            Action::Save => Some("save"),
            Action::Leave => Some("left"),
            Action::Open(Page::Worlds) => Some("play"),
            Action::Open(Page::Multiplayer) => Some("world"),
            Action::Join(_) => Some("play"),
            Action::Open(Page::Help) => Some("book"),
            Action::Open(_) | Action::Back(_) | Action::Next(false) => Some("prev"),
            Action::Next(true) => Some("next"),
            Action::RefreshWorlds => Some("refresh"),
            Action::Trash(true) => Some("trash"),
            Action::Trash(false) => Some("world"),
            Action::New => Some("increase"),
            Action::Slot(_) | Action::Create => Some("play"),
            Action::Exit => Some("exit"),
            _ => None,
        };
        parent
            .spawn((
                Button,
                a,
                Accent(accent),
                Node {
                    width: px(w),
                    height: px(44),
                    border: UiRect::all(px(1)),
                    padding: UiRect::horizontal(px(5)),
                    column_gap: px(9),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                edge(accent, false),
                BackgroundColor(paint(accent, false)),
                BorderRadius::all(px(9)),
            ))
            .with_children(|p| {
                if let Some(symbol) = symbol {
                    self.image(p, symbol, 22., 22.);
                    return;
                }
                if let Some(icon) = icon {
                    self.image(p, icon, 20., 20.);
                }
                let size = if w <= 115. {
                    16.
                } else if w < 170. {
                    17.
                } else {
                    19.
                };
                self.text(p, label, size, CREAM);
            });
    }
}
fn divider(p: &mut ChildSpawnerCommands) {
    p.spawn((
        Node {
            width: percent(100),
            height: px(1),
            flex_shrink: 0.,
            ..default()
        },
        BackgroundColor(crate::theme::LINE),
        FocusPolicy::Pass,
    ));
}
fn row() -> Node {
    Node {
        column_gap: px(10),
        align_items: AlignItems::Center,
        ..default()
    }
}
fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(gap),
        align_items: AlignItems::Center,
        ..default()
    }
}

impl Style<'_> {
    fn page(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Session,
        m: &Menu,
        images: &mut Assets<Image>,
    ) {
        use Action::*;
        match m.page {
            Page::Play | Page::Map | Page::Inventory | Page::Death => (),
            Page::Loading => {
                self.heading(
                    p,
                    self.locale.format(
                        "world.loading",
                        &[("world", &self.locale.world_title(s.slot, &s.title))],
                    ),
                    GOLD,
                );
                p.spawn((
                    Node {
                        width: px(420),
                        height: px(20),
                        padding: UiRect::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(crate::theme::INSET),
                ))
                .with_children(|q| {
                    q.spawn((
                        render::Fill,
                        Node {
                            height: percent(100),
                            width: percent(0),
                            ..default()
                        },
                        BackgroundColor(crate::theme::FOCUS),
                        bevel(self.assets),
                    ));
                });
                p.spawn((
                    render::Count,
                    Text::default(),
                    TextFont {
                        font: self.font.clone(),
                        font_size: 18.,
                        ..default()
                    },
                    TextColor(CREAM),
                ));
            }
            Page::Multiplayer => self.multiplayer(p, m),
            Page::Pause => {
                self.heading(
                    p,
                    self.locale.text(if s.remote || m.players > 1 {
                        "lan.menu"
                    } else {
                        "pause.title"
                    }),
                    GOLD,
                );
                self.text(
                    p,
                    format!(
                        "{}    ·    {}",
                        self.locale.world_title(s.slot, &s.title),
                        self.locale.text(s.stats.mode_key())
                    ),
                    17.,
                    CREAM,
                );
                if s.remote || m.players > 1 {
                    self.text(
                        p,
                        self.locale.format("lan.players", &[("count", &m.players)]),
                        16.,
                        GOLD,
                    );
                }
                self.button(p, self.locale.text("pause.resume"), Resume, true, 340.);
                if !s.remote {
                    self.button(p, self.locale.text("pause.save"), Save, false, 340.);
                    self.sharing(p, s.shared);
                }
                self.button(
                    p,
                    self.locale.text("pause.settings"),
                    Open(Page::Settings),
                    false,
                    340.,
                );
                self.button(
                    p,
                    self.locale.text("home.controls"),
                    Open(Page::Help),
                    false,
                    340.,
                );
                self.button(
                    p,
                    self.locale
                        .text(if s.remote { "lan.leave" } else { "pause.leave" }),
                    Leave,
                    false,
                    340.,
                );
            }
            Page::Settings => self.settings(p, if s.menu { Page::Home } else { Page::Pause }),
            Page::Graphics => self.graphics(p, m, Page::Settings),
            Page::Editor => self.editor(p, m, images),
            Page::Home => self.home(p, m),
            Page::Help => self.bindings(p, m, m.help_from),
            Page::Worlds | Page::Confirm | Page::Rename => self.worlds(p, m),
            Page::Create => self.create(p, s, m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input_app(page: Page) -> App {
        let mut app = App::new();
        app.insert_resource(Locale::read(Language::Pl))
            .init_resource::<Controls>()
            .init_resource::<Graphics>()
            .init_resource::<ChunkEntities>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Menu { page, ..default() })
            .insert_resource(Session {
                slot: 1,
                menu: true,
                ..default()
            })
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .add_systems(Update, input);
        app.world_mut().spawn((
            Window {
                focused: true,
                ..default()
            },
            CursorOptions::default(),
        ));
        app
    }

    fn key(app: &mut App, code: KeyCode) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.reset_all();
        input.press(code);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }

    fn button(action: Action, state: Interaction) -> impl Bundle {
        (
            action,
            Accent(false),
            state,
            BackgroundColor::default(),
            BorderColor::default(),
        )
    }

    #[test]
    fn dropdown_consumes_escape_and_outside_clicks_then_commits_the_focused_option() {
        let mut app = input_app(Page::Create);
        let mode = || {
            Some(Select {
                id: "world.mode",
                focus: 0,
            })
        };
        for (i, active) in [false, true].into_iter().enumerate() {
            app.world_mut().spawn((
                button(Action::Mode(active), Interaction::None),
                widgets::Choice(i),
            ));
        }
        app.world_mut().resource_mut::<Menu>().select = mode();
        key(&mut app, KeyCode::ArrowDown);
        assert_eq!(app.world().resource::<Menu>().select.unwrap().focus, 1);
        assert!(!app.world().resource::<Session>().stats.creative);
        key(&mut app, KeyCode::Escape);
        let menu = app.world().resource::<Menu>();
        assert!(menu.select.is_none() && menu.page == Page::Create);
        app.world_mut().resource_mut::<Menu>().select = mode();
        // An underlying button must not receive the dismissal click.
        app.world_mut()
            .spawn(button(Action::Share(true), Interaction::Pressed));
        app.world_mut()
            .spawn(button(Action::Dismiss, Interaction::Pressed));
        app.update();
        assert!(app.world().resource::<Menu>().select.is_none());
        assert!(!app.world().resource::<Session>().shared);
        app.world_mut().resource_mut::<Menu>().select = mode();
        key(&mut app, KeyCode::End);
        key(&mut app, KeyCode::Enter);
        assert!(app.world().resource::<Menu>().select.is_none());
        assert!(app.world().resource::<Session>().stats.creative);
    }

    #[test]
    fn slider_drag_survives_recreating_the_track_and_stops_on_release() {
        use bevy::ui::RelativeCursorPosition;
        let mut app = input_app(Page::Graphics);
        let track = |value, x, state| {
            (
                widgets::Slider {
                    id: "graphics.fov",
                    action: Action::Fov,
                    range: [40, 100, 5],
                    value,
                },
                RelativeCursorPosition {
                    cursor_over: true,
                    normalized: Some(Vec2::new(x, 0.)),
                },
                state,
            )
        };
        app.world_mut().resource_mut::<Menu>().pending.fov = 40;
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        let id = app
            .world_mut()
            .spawn(track(40, 0., Interaction::Pressed))
            .id();
        app.update();
        assert_eq!(app.world().resource::<Menu>().pending.fov, 70);
        app.world_mut().despawn(id);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
        let id = app
            .world_mut()
            .spawn(track(70, 0.8, Interaction::None))
            .id();
        app.update();
        assert_eq!(app.world().resource::<Menu>().pending.fov, 100);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        app.world_mut()
            .entity_mut(id)
            .insert(track(100, 0., Interaction::None));
        app.update();
        assert_eq!(app.world().resource::<Menu>().pending.fov, 100);
        assert!(app.world().resource::<Menu>().sliding.is_none());
        assert_ne!(app.world().resource::<Graphics>().fov, 100);
    }

    #[test]
    fn lost_station_closes_its_recipes_without_leaking_into_the_backpack() {
        let mut app = App::new();
        let pos = IVec3::new(0, 100, -2);
        let mut world = crate::world::World::generate(42, default());
        world.set(pos, Some(Block::ToolBench));
        let mut menu = Menu::default();
        let mut cursor = CursorOptions::default();
        menu.open_station(Station::Tools, &mut cursor);
        app.insert_resource(world)
            .insert_resource(menu)
            .insert_resource(Session {
                slot: 1,
                ..default()
            })
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, validate_inventory);
        app.world_mut().spawn(cursor);
        app.world_mut().spawn((
            crate::player::Player::default(),
            Transform::from_xyz(0.5, 100.5, 0.5),
        ));
        app.update();
        assert!(app.world().resource::<Menu>().page == Page::Inventory);
        app.world_mut()
            .resource_mut::<crate::world::World>()
            .set(pos, Some(Block::Armorer));
        app.update();
        let m = app.world().resource::<Menu>();
        assert!(m.page == Page::Play && m.workshop.is_none() && m.station.is_none());
    }

    #[test]
    fn radius_in_each_unit() {
        assert_eq!(radius("625", true), Some(10000));
        assert_eq!(radius("10000", false), Some(10000));
        assert_eq!(radius("4096", true), Some(MAX_RADIUS));
        assert_eq!(radius("4097", true), None);
        assert_eq!(radius("65536", false), Some(MAX_RADIUS));
        assert_eq!(radius("65537", false), None);
        assert_eq!(radius("15", false), None);
        assert_eq!(radius("", true), None);
    }
}
