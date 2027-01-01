mod combat;
pub use combat::tool_details;
mod sidebar;
mod training;
use super::*;
use crate::{
    game::Stats,
    pack::{Row, SLOTS, Stack, WIDTH, recipes},
};

#[derive(Resource)]
pub struct Icons(
    pub [Handle<Image>; Block::ALL.len()],
    pub [Handle<Image>; 5],
);
impl Icons {
    pub(crate) fn item(&self, b: Block, basic: bool) -> Handle<Image> {
        if basic && let Some(i) = b.tool_index() {
            self.1[i].clone()
        } else {
            self.0[b as usize].clone()
        }
    }
}
use crate::game::inventory::Selection;
pub(super) use crate::game::inventory::{EQUIP, Pick};
#[derive(PartialEq)]
pub struct BarState(Row, usize, bool);
impl Menu {
    fn selection(&self) -> Selection {
        Selection {
            picked: self.picked,
            chest: self.chest,
        }
    }
    pub(super) fn stack(&self, s: &Session, i: usize) -> Option<Stack> {
        self.selection().stack(s, i)
    }
    pub(super) fn item(&mut self, s: &Session, i: usize, right: bool, quick: bool) {
        self.requests
            .push(Order::Item(i, right, quick, self.picked, self.chest));
        // Predict just the pointer state. The server commits the actual transfer.
        let mut preview = Session {
            stats: Stats {
                creative: s.stats.creative,
                gear: s.stats.gear,
                pack: s.stats.pack,
                ..default()
            },
            ..default()
        };
        if let Some(p) = self.chest
            && let Some(chest) = s.chests.get(&p)
        {
            preview.chests.insert(p, *chest);
        }
        let mut selection = self.selection();
        selection.item(&mut preview, i, right, quick);
        self.picked = selection.picked;
    }
}
#[derive(Component)]
pub struct DragIcon;

pub fn drag_icon(
    mut commands: Commands,
    menu: Res<Menu>,
    window: Single<&Window>,
    icons: Res<Icons>,
    scale: Res<UiScale>,
    mut icon: Query<(Entity, &mut Node), With<DragIcon>>,
) {
    let drag = menu
        .drag
        .zip(window.cursor_position())
        .filter(|((_, start), pos)| menu.page == Page::Inventory && start.distance(*pos) > 5.);
    let Some((((block, basic), _), pos)) = drag else {
        for (id, _) in &icon {
            commands.entity(id).despawn();
        }
        return;
    };
    let left = px(pos.x / scale.0 - 20.);
    let top = px(pos.y / scale.0 - 20.);
    if let Ok((_, mut node)) = icon.single_mut() {
        node.left = left;
        node.top = top;
    } else {
        commands.spawn((
            DragIcon,
            GlobalZIndex(50),
            FocusPolicy::Pass,
            ImageNode::new(icons.item(block, basic)),
            Node {
                position_type: PositionType::Absolute,
                left,
                top,
                width: px(40),
                height: px(40),
                ..default()
            },
        ));
    }
}
#[derive(Component)]
pub struct Bar;

fn panel(assets: &AssetServer, width: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(532),
            padding: UiRect {
                top: px(14),
                ..UiRect::all(px(20))
            },
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..column(10.)
        },
        frame(assets),
    )
}
fn cell(active: bool, width: f32, height: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            border: UiRect::all(px(if active { 3 } else { 1 })),
            justify_content: JustifyContent::Center,
            ..column(3.)
        },
        BackgroundColor(if active {
            paint(true, false)
        } else {
            crate::theme::SLOT
        }),
        edge(active, false),
        BoxShadow::new(
            if active {
                crate::theme::FOCUS.with_alpha(0.55)
            } else {
                Color::BLACK.with_alpha(0.35)
            },
            px(0),
            px(1),
            px(1),
            px(if active { 5 } else { 2 }),
        ),
        BorderRadius::all(px(4)),
    )
}
impl Style<'_> {
    fn badge(&self, p: &mut ChildSpawnerCommands, label: String, top: bool) {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: if top { px(1) } else { Val::Auto },
                top: if top { px(1) } else { Val::Auto },
                right: if top { Val::Auto } else { px(1) },
                bottom: if top { Val::Auto } else { px(1) },
                padding: UiRect::horizontal(px(3)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.06, 0.86)),
            BorderRadius::all(px(4)),
            FocusPolicy::Pass,
        ))
        .with_children(|q| self.text(q, label, 13., CREAM));
    }
    fn sprite(&self, p: &mut ChildSpawnerCommands, icons: &Icons, b: Block, size: f32) {
        self.item_sprite(p, icons, b, false, size);
    }
    fn item_sprite(
        &self,
        p: &mut ChildSpawnerCommands,
        icons: &Icons,
        b: Block,
        basic: bool,
        size: f32,
    ) {
        p.spawn((
            ImageNode::new(icons.item(b, basic)),
            Node {
                width: px(size),
                height: px(size),
                ..default()
            },
            FocusPolicy::Pass,
        ));
    }
    fn slots(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Stats,
        icons: &Icons,
        first: usize,
        menu: Option<&Menu>,
        items: &Row,
    ) {
        p.spawn(Node {
            column_gap: px(5),
            ..row()
        })
        .with_children(|q| {
            for i in first..first + WIDTH {
                let marked = matches!(menu.and_then(|m|m.picked),Some(Pick::Source(j,_)) if j==i);
                let active = i == s.selected || marked;
                let size = if menu.is_some() { 50. } else { 55. };
                let mut slot = q.spawn(cell(active, size, size));
                if menu.is_some() {
                    slot.insert((Button, Action::Belt(i), Accent(active)));
                }
                slot.with_children(|r| {
                    if let Some(stack) = items[i - first] {
                        self.item_sprite(
                            r,
                            icons,
                            stack.block,
                            stack.condition.is_some_and(|c| c.basic),
                            size - 10.,
                        );
                        if let Some(c) = stack.condition {
                            let ratio = f32::from(c.left) / f32::from(c.max());
                            r.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(4),
                                    bottom: px(3),
                                    width: px(size - 12.),
                                    height: px(5),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb_u8(22, 20, 30)),
                                FocusPolicy::Pass,
                            ))
                            .with_children(|bar| {
                                bar.spawn((
                                    Node {
                                        width: percent(ratio * 100.),
                                        height: percent(100),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1. - ratio, ratio, 0.2)),
                                    FocusPolicy::Pass,
                                ));
                            });
                        } else if stack.count > 1 && (!s.creative || menu.is_some()) {
                            self.badge(r, stack.count.to_string(), false);
                        }
                    }
                    if first == 0 {
                        self.badge(r, (i + 1).to_string(), true);
                    }
                });
            }
        });
    }
    pub(super) fn inventory(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Session,
        m: &Menu,
        icons: &Icons,
        controls: &Controls,
    ) {
        let stats = &s.stats;
        p.spawn(Node {
            column_gap: px(18),
            ..row()
        })
        .with_children(|q| {
            if let Some(pos) = m.chest {
                let chest = s.chests.get(&pos).copied().unwrap_or_default();
                q.spawn(panel(self.assets, 544.)).with_children(|r| {
                    r.spawn(row()).with_children(|h| {
                        self.sprite(h, icons, Block::Chest, 52.);
                        self.text(
                            h,
                            self.locale
                                .format("inventory.chest", &[("count", &(chest.used()))]),
                            23.,
                            CREAM,
                        );
                        self.button(
                            h,
                            self.locale.text("inventory.sort"),
                            Action::SortChest,
                            false,
                            132.,
                        );
                    });
                    self.text(r, self.locale.text("inventory.transfer"), 16., CREAM);
                    r.spawn(column(5.)).with_children(|grid| {
                        for (row, items) in chest.0.iter().enumerate() {
                            self.slots(grid, stats, icons, SLOTS + row * WIDTH, Some(m), items);
                        }
                    });
                    self.text(r, self.locale.text("inventory.stash_hint"), 16., GOLD);
                    r.spawn(row()).with_children(|h| {
                        self.button(
                            h,
                            self.locale.text("inventory.stash"),
                            Action::Store(true),
                            false,
                            230.,
                        );
                        self.button(
                            h,
                            self.locale.text("inventory.take"),
                            Action::Store(false),
                            true,
                            245.,
                        );
                    });
                });
            } else {
                q.spawn(panel(self.assets, 438.))
                    .with_children(|r| self.sidebar(r, stats, m, icons));
            }
            q.spawn(panel(self.assets, 544.)).with_children(|r| {
                r.spawn(Node {
                    width: px(490),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|h| {
                    let used = stats.pack.0[1..].iter().flatten().flatten().count();
                    self.text(
                        h,
                        self.locale
                            .format("inventory.backpack", &[("used", &(used))]),
                        23.,
                        CREAM,
                    );
                    self.button(
                        h,
                        self.locale.text("inventory.sort"),
                        Action::Sort,
                        false,
                        132.,
                    );
                });
                if m.chest.is_some() {
                    self.text(r, self.locale.text("inventory.title"), 19., CREAM);
                    self.text(r, self.locale.text("inventory.click"), 16., GOLD);
                } else if stats.creative {
                    self.text(r, self.locale.text("inventory.catalog"), 15., CREAM);
                    r.spawn(Node {
                        column_gap: px(4),
                        row_gap: px(4),
                        width: px(496),
                        flex_wrap: FlexWrap::Wrap,
                        ..row()
                    })
                    .with_children(|q| {
                        for b in Block::ALL.into_iter().filter(|b| b.catalog()) {
                            let active = m.picked == Some(Pick::Catalog(b));
                            q.spawn((
                                cell(active, 27., 27.),
                                Button,
                                Action::Pick(b),
                                Accent(active),
                            ))
                            .with_children(|t| {
                                self.sprite(t, icons, b, 24.);
                            });
                        }
                    });
                } else {
                    self.text(r, self.locale.text("inventory.click"), 16., CREAM);
                }
                if !stats.creative {
                    combat::card(r);
                }
                r.spawn(column(5.)).with_children(|grid| {
                    for row in 1..4 {
                        self.slots(grid, stats, icons, row * WIDTH, Some(m), &stats.pack.0[row]);
                    }
                });
                let hint = if !s.message.is_empty() {
                    s.message.render(self.locale)
                } else {
                    match m.picked {
                        Some(Pick::Catalog(b)) => self.locale.format(
                            "inventory.select",
                            &[("item", &(self.locale.text(b.name_key())))],
                        ),
                        Some(Pick::Source(i, n)) => self.locale.format(
                            "inventory.move",
                            &[
                                (
                                    "item",
                                    &(m.stack(s, i).map_or("", |stack| {
                                        self.locale.text(stack.block.name_key())
                                    })),
                                ),
                                ("n", &(n)),
                            ],
                        ),
                        None if !stats.creative => self.locale.text("inventory.inspect").into(),
                        None => self.locale.text("inventory.pick").into(),
                    }
                };
                self.text(r, hint, 16., GOLD);
                self.slots(r, stats, icons, 0, Some(m), &stats.pack.0[0]);
            });
        });
        self.button(
            p,
            &self.locale.format(
                "inventory.close",
                &[("key", &(controls.label(CommandKey::Bag, self.locale)))],
            ),
            Action::Resume,
            true,
            260.,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn hotbar(
    menu: Res<Menu>,
    locale: Res<crate::i18n::Locale>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    icons: Res<Icons>,
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    roots: Query<Entity, With<Bar>>,
    mut last: Local<Option<BarState>>,
) {
    let s = &session.stats;
    let state = (!matches!(menu.page, Page::Inventory | Page::Map | Page::Editor)
        && !menu.hide_hud
        && !session.menu
        && (!cursor.visible || (session.slot == 0 && s.creative)))
        .then_some(BarState(s.pack.0[0], s.selected, s.creative));
    if *last == state {
        return;
    }
    *last = state;
    for root in &roots {
        commands.entity(root).despawn();
    }
    if last.is_none() {
        return;
    }
    let ui = Style {
        locale: &locale,
        portrait_image: default(),
        assets: &assets,
        font: assets.load("ui/menu/Lato-Bold.ttf"),
    };
    commands
        .spawn((
            Bar,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                bottom: px(12),
                align_items: AlignItems::Center,
                ..column(8.)
            },
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::all(px(8)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(crate::theme::GLASS),
                BorderRadius::all(px(13)),
                BoxShadow::new(Color::BLACK.with_alpha(0.5), px(0), px(4), px(0), px(4)),
                BorderColor::all(crate::theme::LINE),
            ))
            .with_children(|q| ui.slots(q, s, &icons, 0, None, &s.pack.0[0]));
        });
}
