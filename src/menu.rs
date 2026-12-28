//! Menu state, navigation and shared widgets. Page builders live in child modules.
mod input;
mod render;
mod settings;
use crate::i18n::{Language, Locale};
use crate::{
    ChunkEntities,
    controls::{ACTIONS, CommandKey, Controls},
    game::Session,
    graphics::{Graphics, Screen, ShaderStyle},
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
mod worlds;
pub use inventory::{Icons, drag_icon, hotbar};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Home,
    Editor,
    Worlds,
    Rename,
    Confirm,
    Create,
    Help,
    Inventory,
    Graphics,
    Settings,
    Pause,
    Loading,
    Play,
}

#[derive(Resource, Default)]
pub struct Menu {
    entries: Vec<Entry>,
    index: usize,
    trash: bool,
    name: String,
    editing: bool,
    revision: u64,
    selected: usize,
    pub(super) chest: Option<IVec3>,
    pub(super) page: Page,
    pub(super) look: Look,
    pub(super) preview: Look,
    pub(super) angle: f32,
    draft: Option<String>,
    pending: Graphics,
    sizes: Vec<(u32, u32)>,
    keys: Controls,
    capture: Option<CommandKey>,
    pub(super) training: bool,
    pub(super) workshop: Option<usize>,
    picked: Option<inventory::Pick>,
    drag: Option<((Block, bool), Vec2)>,
    pub wait_release: bool,
    pub leave: bool,
    pub save: bool,
    pub launch: Option<bool>,
}
#[derive(Component)]
pub(super) struct Root;
#[derive(Component, Clone, Copy)]
pub(super) enum Action {
    Open(Page),
    SetLanguage(Language),
    Race(Race),
    Sex(crate::avatar::Sex),
    Swatch(usize, usize),
    Turn(f32),
    SaveLook,
    Slot(usize),
    New,
    Name,
    Rename(usize),
    Remove(usize),
    Restore(usize),
    Confirm,
    SaveName,
    Trash,
    Next(bool),
    Exit,
    Resume,
    Save,
    Leave,
    Distance(i32),
    Fov(i32),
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
    Craft(usize),
    Forge(usize, bool),
    Sort,
    SortChest,
    Store(bool),
    Tailor(crate::game::Layer, usize),
    Workshop(Option<usize>),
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
fn paint(accent: bool, hover: bool) -> Color {
    match (accent, hover) {
        (true, true) => Color::srgb_u8(36, 132, 125),
        (true, false) => Color::srgb_u8(22, 89, 87),
        (false, true) => Color::srgb_u8(46, 70, 91),
        (false, false) => Color::srgb_u8(23, 38, 56),
    }
}
const GOLD: Color = Color::srgb_u8(255, 209, 127);
const CREAM: Color = Color::srgb_u8(255, 247, 222);
fn edge(accent: bool, hover: bool) -> BorderColor {
    BorderColor::all(if hover {
        GOLD
    } else if accent {
        Color::srgb_u8(98, 192, 174)
    } else {
        Color::srgb_u8(55, 78, 99)
    })
}

impl Menu {
    pub fn open_chest(&mut self, pos: IVec3, cursor: &mut CursorOptions) {
        self.chest = Some(pos);
        self.page = Page::Inventory;
        self.drag = None;
        self.picked = None;
        cursor.visible = true;
        cursor.grab_mode = CursorGrabMode::None;
    }
    pub fn loading(&mut self) {
        self.page = Page::Loading;
    }
    fn resume(&mut self, cursor: &mut CursorOptions, mouse: &ButtonInput<MouseButton>) {
        self.chest = None;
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
        let icon = match a {
            Action::Open(Page::Editor) => None,
            Action::Open(Page::Graphics) => Some("gear"),
            Action::Resume if w > 300. => Some("play"),
            Action::Save => Some("save"),
            Action::Leave => Some("left"),
            Action::Open(Page::Worlds) => Some("book"),
            Action::Open(Page::Help) => Some("book"),
            Action::Open(_) => Some("left"),
            Action::New => Some("plus"),
            Action::Slot(_) | Action::Create => Some("play"),
            Action::Exit => Some("close"),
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
                    border: UiRect::all(px(1)),
                    padding: UiRect::horizontal(px(5)),
                    column_gap: px(9),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                edge(accent, false),
                BackgroundColor(paint(accent, false)),
                BorderRadius::all(px(14)),
            ))
            .with_children(|p| {
                if let Some(icon) = icon {
                    self.image(p, icon, 20., 20.);
                }
                self.text(p, label, if w == 90. { 16. } else { 19. }, CREAM);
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
    fn page(&self, p: &mut ChildSpawnerCommands, s: &Session, m: &Menu) {
        use Action::*;
        let back = if s.menu { Page::Home } else { Page::Pause };
        match m.page {
            Page::Play | Page::Inventory => return,
            Page::Loading => {
                self.text(
                    p,
                    self.locale.format(
                        "world.loading",
                        &[("world", &self.locale.world_title(s.slot, &s.title))],
                    ),
                    28.,
                    GOLD,
                );
                p.spawn((
                    Node {
                        width: px(420),
                        height: px(20),
                        padding: UiRect::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(42, 57, 79)),
                ))
                .with_children(|q| {
                    q.spawn((
                        render::Fill,
                        Node {
                            height: percent(100),
                            width: percent(0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(78, 203, 157)),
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
            Page::Pause => {
                self.text(p, self.locale.text("pause.title"), 32., GOLD);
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
                self.button(p, self.locale.text("pause.resume"), Resume, true, 340.);
                self.button(p, self.locale.text("pause.save"), Save, false, 340.);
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
                self.button(p, self.locale.text("pause.leave"), Leave, false, 340.);
            }
            Page::Settings => self.settings(p, if s.menu { Page::Home } else { Page::Pause }),
            Page::Graphics => self.graphics(p, m, Page::Settings),
            Page::Editor => self.editor(p, m),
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
