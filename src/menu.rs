//! Menu state, navigation and shared widgets. Page builders live in child modules.
mod death;
mod input;
pub use death::life_screen;
mod render;
mod settings;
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
mod editor;
mod inventory;
use crate::avatar::{Look, Race};
use crate::game::inventory::Order;
mod worlds;
pub use inventory::{Icons, drag_icon, hotbar, tool_details};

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
            Self::Materials | Self::Basic | Self::Camp | Self::Benches => None,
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
    entries: Vec<Entry>,
    index: usize,
    trash: bool,
    pub(crate) name: String,
    editing: bool,
    revision: u64,
    selected: usize,
    pub(super) chest: Option<IVec3>,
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
    Sort,
    SortChest,
    Store(bool),
    Workshop(Option<WorkPage>),
    Training,
    Invest(usize),
    Talent(u8),
    Vsync(bool),
    ScreenMode(Screen),
    Resolution(i32),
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

fn frame(assets: &AssetServer) -> impl Bundle {
    (
        skin(assets, "ui/menu/filigree.png", 74.),
        BackgroundColor(crate::theme::PANEL),
        BorderColor::all(crate::theme::LINE),
        BorderRadius::all(px(8)),
        BoxShadow::new(Color::BLACK.with_alpha(0.48), px(0), px(7), px(1), px(18)),
    )
}

pub(crate) fn bevel(assets: &AssetServer) -> ImageNode {
    skin(assets, "ui/menu/bevel.png", 9.)
}

fn paint(accent: bool, hover: bool) -> Color {
    match (accent, hover) {
        (true, true) => Color::srgb_u8(41, 118, 150),
        (true, false) => Color::srgb_u8(24, 81, 113),
        (false, true) => Color::srgb_u8(60, 85, 114),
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
    pub(crate) fn requests_pause(&self) -> bool {
        // Settings, controls and graphics opened from Pause keep it paused.
        !matches!(
            self.page,
            Page::Play | Page::Inventory | Page::Map | Page::Death
        )
    }
    pub fn open_station(&mut self, station: Station, cursor: &mut CursorOptions) {
        self.chest = None;
        self.station = Some(station);
        self.workshop = Some(WorkPage::first(self.station));
        self.page = Page::Inventory;
        self.training = false;
        self.picked = None;
        self.drag = None;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
    pub fn open_chest(&mut self, pos: IVec3, cursor: &mut CursorOptions) {
        self.station = None;
        self.chest = Some(pos);
        self.page = Page::Inventory;
        self.drag = None;
        self.picked = None;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
    pub(crate) fn clamp_servers(&mut self) {
        self.index = self.index.min(self.servers.len().saturating_sub(1) / 6);
    }
    pub fn loading(&mut self) {
        self.station = None;
        self.page = Page::Loading;
    }
    fn resume(&mut self, cursor: &mut CursorOptions, mouse: &ButtonInput<MouseButton>) {
        self.chest = None;
        if self.station.take().is_some() {
            self.workshop = None;
        }
        self.picked = None;
        self.drag = None;
        self.page = Page::Play;
        self.wait_release = mouse.pressed(MouseButton::Left);
        cursor.visible = false;
        cursor.grab_mode = CursorGrabMode::Locked;
    }
}
struct Style<'a> {
    locale: &'a Locale,
    assets: &'a AssetServer,
    font: Handle<Font>,
    portrait_image: Handle<Image>,
}
impl Style<'_> {
    // Align page titles to the 70 px header in the nine-slice frame.
    fn heading(&self, parent: &mut ChildSpawnerCommands, title: impl Into<String>, color: Color) {
        parent
            .spawn(Node {
                height: px(62),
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
            Action::Open(Page::Worlds | Page::Multiplayer) => Some("world"),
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
                    height: px(48),
                    border: UiRect {
                        bottom: px(if accent { 3 } else { 1 }),
                        ..UiRect::all(px(1))
                    },
                    padding: UiRect::horizontal(px(5)),
                    column_gap: px(9),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                edge(accent, false),
                BackgroundColor(paint(accent, false)),
                BorderRadius::all(px(5)),
                bevel(self.assets),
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
    fn language(&self, p: &mut ChildSpawnerCommands) {
        p.spawn(row()).with_children(|q| {
            self.text(q, self.locale.text("language.title"), 18., CREAM);
            for (key, lang) in [("language.pl", Language::Pl), ("language.en", Language::En)] {
                self.button(
                    q,
                    self.locale.text(key),
                    Action::SetLanguage(lang),
                    self.locale.language == lang,
                    116.,
                );
            }
        });
    }
    fn page(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Session,
        m: &Menu,
        images: &mut Assets<Image>,
    ) {
        use Action::*;
        let back = if s.menu { Page::Home } else { Page::Pause };
        match m.page {
            Page::Play | Page::Map | Page::Inventory | Page::Death => return,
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
            Page::Multiplayer => {
                self.heading(p, self.locale.text("lan.title"), GOLD);
                if m.connecting {
                    self.text(p, self.locale.text("lan.connecting"), 18., CREAM);
                } else if m.servers.is_empty() {
                    self.text(p, self.locale.text("lan.search"), 18., CREAM);
                } else {
                    for (addr, title) in m.servers.iter().skip(m.index * 6).take(6) {
                        self.button(p, &format!("{title}   ·   {addr}"), Join(*addr), true, 590.);
                    }
                    if m.servers.len() > 6 {
                        self.button(p, self.locale.text("lan.next"), Next(true), false, 340.);
                    }
                }
                self.button(
                    p,
                    self.locale.text("world.back"),
                    Back(Page::Home),
                    false,
                    340.,
                );
            }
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
            Page::Help => self.bindings(p, m, back),
            Page::Worlds | Page::Confirm | Page::Rename => self.worlds(p, m),
            Page::Create => self.create(p, s, m),
        }
        if !s.message.is_empty() {
            self.text(p, s.message.render(self.locale), 16., GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
