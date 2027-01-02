mod fire;
pub use fire::update_meters;
mod tooltip;
pub use tooltip::show_tooltip;
mod sidebar;
mod training;
mod workshop;
use super::*;
use crate::{
    game::Stats,
    pack::{BASE_ROWS, CHEST_START, Row, Stack, WIDTH, recipes},
};

/// A player can fall out of reach, or another player can remove a block
/// while the inventory is open. The server independently checks every order.
pub fn validate_inventory(
    mut menu: ResMut<Menu>,
    session: Res<Session>,
    world: Res<crate::world::World>,
    eye: Single<&Transform, With<crate::player::Player>>,
    mut cursor: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    if session.slot == 0
        || session.menu
        || menu.page != Page::Inventory
        || (menu.chest.is_none() && menu.fire.is_none() && menu.station.is_none())
    {
        return;
    }
    let valid = crate::game::inventory::focused(&world, *eye).is_some_and(|(p, b)| {
        (menu.chest == Some(p) && b.chest())
            || menu.fire == Some((p, b))
            || menu
                .station
                .is_some_and(|kind| Station::from_block(b) == Some(kind))
    });
    if !valid {
        menu.resume(&mut cursor, &mouse);
    }
}

#[derive(Resource)]
pub struct Icons(
    pub [Handle<Image>; Block::ALL.len()],
    pub [Handle<Image>; 5],
    pub Handle<Image>,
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

fn panel(width: f32, height: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            padding: UiRect {
                top: px(14),
                ..UiRect::all(px(20))
            },
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..column(10.)
        },
        frame(),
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
        BorderRadius::all(px(8)),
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
                let size = if menu.is_some() { 58. } else { 55. };
                let height = if menu.is_some()
                    && (first >= CHEST_START || s.pack.capacity() > crate::pack::SLOTS)
                {
                    49.
                } else {
                    size
                };
                let mut slot = q.spawn(cell(active, size, height));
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
                            height - 8.,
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
                                    BackgroundColor(if ratio < 0.25 {
                                        crate::theme::DANGER
                                    } else if ratio < 0.5 {
                                        GOLD
                                    } else {
                                        crate::theme::FOCUS
                                    }),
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
    fn pack_heading(&self, parent: &mut ChildSpawnerCommands, title: String, action: Action) {
        parent
            .spawn(Node {
                width: percent(100),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            })
            .with_children(|h| {
                self.text(h, title, 23., CREAM);
                self.button(h, self.locale.text("inventory.sort"), action, false, 122.);
            });
    }

    fn catalog(&self, parent: &mut ChildSpawnerCommands, m: &Menu, icons: &Icons) {
        parent
            .spawn(Node {
                column_gap: px(4),
                row_gap: px(4),
                width: px(558),
                flex_wrap: FlexWrap::Wrap,
                ..row()
            })
            .with_children(|q| {
                for b in Block::ALL.into_iter().filter(|b| b.catalog()) {
                    let active = m.picked == Some(Pick::Catalog(b));
                    q.spawn((
                        cell(active, 29., 29.),
                        Button,
                        Action::Pick(b),
                        Accent(active),
                    ))
                    .with_children(|t| self.sprite(t, icons, b, 25.));
                }
            });
    }

    pub(super) fn inventory(
        &self,
        p: &mut ChildSpawnerCommands,
        s: &Session,
        m: &Menu,
        icons: &Icons,
    ) {
        let stats = &s.stats;
        let height = if stats.creative && stats.pack.backpack().is_some() && m.chest.is_none() {
            648.
        } else {
            510.
        };
        p.spawn(Node {
            column_gap: px(16),
            ..row()
        })
        .with_children(|q| {
            if let Some(pos) = m.chest {
                let chest = s.chests.get(&pos).copied().unwrap_or_default();
                q.spawn(panel(606., height)).with_children(|r| {
                    self.pack_heading(
                        r,
                        self.locale.format(
                            if chest.matches(Block::LargeChest) {
                                "inventory.large_chest"
                            } else {
                                "inventory.chest"
                            },
                            &[("count", &chest.used()), ("max", &chest.capacity())],
                        ),
                        Action::SortChest,
                    );
                    r.spawn(column(5.)).with_children(|grid| {
                        for (row, items) in chest.0.iter().enumerate() {
                            self.slots(
                                grid,
                                stats,
                                icons,
                                CHEST_START + row * WIDTH,
                                Some(m),
                                items,
                            );
                        }
                    });
                    r.spawn(Node {
                        height: px(62),
                        justify_content: JustifyContent::End,
                        ..column(10.)
                    })
                    .with_children(|h| {
                        divider(h);
                        h.spawn(row()).with_children(|a| {
                            self.button(
                                a,
                                self.locale.text("inventory.stash"),
                                Action::Store(true),
                                false,
                                276.,
                            );
                            self.button(
                                a,
                                self.locale.text("inventory.take"),
                                Action::Store(false),
                                true,
                                276.,
                            );
                        });
                    });
                });
            } else if let Some((pos, kind)) = m.fire {
                q.spawn(panel(478., height))
                    .with_children(|r| self.cooking(r, s, pos, kind, icons));
            } else {
                q.spawn(panel(478., height))
                    .with_children(|r| self.sidebar(r, stats, m, icons));
            }
            q.spawn(panel(606., height)).with_children(|r| {
                let used = stats.pack.0[1..BASE_ROWS]
                    .iter()
                    .flatten()
                    .flatten()
                    .count();
                self.pack_heading(
                    r,
                    self.locale.format("inventory.main", &[("used", &used)]),
                    Action::Sort,
                );
                if m.chest.is_none() && stats.creative {
                    self.catalog(r, m, icons);
                }
                r.spawn(column(5.)).with_children(|grid| {
                    for row in 1..BASE_ROWS {
                        self.slots(grid, stats, icons, row * WIDTH, Some(m), &stats.pack.0[row]);
                    }
                });
                if let Some(bag) = stats.pack.backpack() {
                    let extra = &stats.pack.0[BASE_ROWS..];
                    r.spawn(Node {
                        width: percent(100),
                        align_items: AlignItems::Start,
                        ..column(5.)
                    })
                    .with_children(|grid| {
                        grid.spawn(Node {
                            width: percent(100),
                            ..row()
                        })
                        .with_children(|label| {
                            self.sprite(label, icons, bag, 22.);
                            self.text(
                                label,
                                self.locale.format(
                                    "inventory.backpack",
                                    &[
                                        ("used", &extra.iter().flatten().flatten().count()),
                                        ("max", &(extra.len() * WIDTH)),
                                    ],
                                ),
                                16.,
                                GOLD,
                            );
                            label.spawn((
                                Node {
                                    flex_grow: 1.,
                                    height: px(1),
                                    ..default()
                                },
                                BackgroundColor(crate::theme::LINE),
                            ));
                        });
                        for (i, items) in extra.iter().enumerate() {
                            self.slots(grid, stats, icons, (BASE_ROWS + i) * WIDTH, Some(m), items);
                        }
                    });
                }
                r.spawn(Node {
                    width: percent(100),
                    align_items: AlignItems::Start,
                    ..column(5.)
                })
                .with_children(|bottom| {
                    bottom
                        .spawn(Node {
                            width: percent(100),
                            ..row()
                        })
                        .with_children(|heading| {
                            self.text(
                                heading,
                                self.locale.text("inventory.quickbar"),
                                15.,
                                crate::theme::MUTED,
                            );
                            heading.spawn((
                                Node {
                                    flex_grow: 1.,
                                    height: px(1),
                                    ..default()
                                },
                                BackgroundColor(crate::theme::LINE),
                            ));
                        });
                    self.slots(bottom, stats, icons, 0, Some(m), &stats.pack.0[0]);
                });
            });
        });
        p.spawn(Node {
            width: px(if m.chest.is_some() { 1228 } else { 1100 }),
            justify_content: JustifyContent::End,
            ..row()
        })
        .with_children(|footer| {
            if !s.message.is_empty() {
                footer
                    .spawn((
                        Node {
                            height: px(44),
                            padding: UiRect::horizontal(px(16)),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(crate::theme::GLASS),
                        BorderRadius::all(px(9)),
                    ))
                    .with_children(|note| {
                        self.text(note, s.message.render(self.locale), 16., GOLD)
                    });
            }
            self.button(
                footer,
                self.locale.text("inventory.close"),
                Action::Resume,
                false,
                160.,
            );
        });
        tooltip::overlay(p);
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
        select: None,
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
