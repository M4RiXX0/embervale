mod sidebar;
mod training;
use super::*;
use crate::{
    game::Stats,
    pack::{LIMIT, Row, SLOTS, Stack, WIDTH, recipes},
};

#[derive(Resource)]
pub struct Icons(
    pub [Handle<Image>; Block::ALL.len()],
    pub [Handle<Image>; 5],
);
impl Icons {
    fn item(&self, b: Block, basic: bool) -> Handle<Image> {
        if basic && let Some(i) = b.tool_index() {
            self.1[i].clone()
        } else {
            self.0[b as usize].clone()
        }
    }
}
// Equipment occupies virtual cells outside both pack and chest ranges.
pub(super) const EQUIP: usize = SLOTS + 3 * WIDTH;

#[derive(PartialEq)]
pub struct BarState(Row, usize, bool, crate::game::Gear);
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pick {
    Catalog(Block),
    Source(usize, u8),
}
impl Menu {
    pub(super) fn stack(&self, s: &Session, i: usize) -> Option<Stack> {
        if i < SLOTS {
            return s.stats.pack.get(i);
        }
        if i >= EQUIP {
            return Some(Stack {
                block: s.stats.gear.equipped(i - EQUIP)?,
                count: 1,
                condition: None,
            });
        }
        s.chests
            .get(&self.chest?)?
            .0
            .as_flattened()
            .get(i - SLOTS)
            .copied()
            .flatten()
    }

    pub(super) fn item(&mut self, s: &mut Session, i: usize, right: bool, quick: bool) {
        s.message.clear();
        if i >= EQUIP {
            let slot = i - EQUIP;
            let result = match self.picked.take() {
                Some(Pick::Source(from, _)) if from < SLOTS => s.stats.equip(slot, Some(from)),
                None if quick || right => s.stats.equip(slot, None),
                None if s.stats.gear.equipped(slot).is_some() => {
                    self.picked = Some(Pick::Source(i, 1));
                    Ok(())
                }
                Some(Pick::Source(from, _)) if from == i => s.stats.equip(slot, None),
                _ => Ok(()),
            };
            if let Err(key) = result {
                s.notify(key);
            }
            return;
        }
        if let Some(Pick::Source(from, _)) = self.picked
            && from >= EQUIP
        {
            self.picked = None;
            if i < SLOTS
                && let Err(key) = s.stats.equip(from - EQUIP, Some(i))
            {
                s.notify(key);
            }
            return;
        }
        if quick {
            self.picked = None;
            if let Some(pos) = self.chest {
                s.chests.entry(pos).or_default().quick(&mut s.stats.pack, i);
            } else {
                if let Some((l, k)) = s.stats.at(i).and_then(Block::garment) {
                    if let Err(key) = s.stats.equip(l.slot(k), Some(i)) {
                        s.notify(key);
                    }
                } else {
                    s.stats.pack.quick(i);
                }
            }
            return;
        }
        if i < WIDTH {
            s.stats.selected = i;
        }

        match self.picked.take() {
            None => {
                if let Some(stack) = self.stack(s, i) {
                    self.picked = Some(Pick::Source(
                        i,
                        if right {
                            stack.count.div_ceil(2)
                        } else {
                            stack.count
                        },
                    ));
                }
            }
            Some(Pick::Catalog(block)) if s.stats.creative && i < SLOTS => s.stats.pack.set(
                i,
                Some(Stack {
                    condition: None,
                    block,
                    count: if right { 1 } else { LIMIT },
                }),
            ),
            Some(Pick::Catalog(_)) => {}
            Some(Pick::Source(from, n)) if from != i => {
                let amount = if right { 1 } else { n };
                let moved = if let Some(pos) = self.chest {
                    s.chests
                        .entry(pos)
                        .or_default()
                        .transfer(&mut s.stats.pack, from, i, amount)
                } else {
                    s.stats.pack.transfer(from, i, amount)
                };
                if moved < n {
                    self.picked = Some(Pick::Source(from, n - moved));
                }
                if moved == 0 {
                    s.notify("inventory.choose_slot");
                }
            }
            _ => {}
        }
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

fn panel(width: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(532),
            padding: UiRect::all(px(20)),
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            ..column(10.)
        },
        BackgroundColor(Color::srgba(0.035, 0.071, 0.12, 0.97)),
        BorderColor::all(Color::srgb_u8(135, 123, 99)),
        BorderRadius::all(px(20)),
    )
}
fn cell(active: bool, width: f32, height: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(height),
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::Center,
            ..column(3.)
        },
        BackgroundColor(paint(active, false)),
        if active {
            BorderColor::all(GOLD)
        } else {
            edge(false, false)
        },
        BorderRadius::all(px(10)),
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
            BorderRadius::all(px(10)),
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
                let size = if menu.is_some() { 50. } else { 60. };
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
                q.spawn(panel(544.)).with_children(|r| {
                    r.spawn(row()).with_children(|h| {
                        self.sprite(h, icons, Block::Chest, 52.);
                        self.text(
                            h,
                            self.locale
                                .format("inventory.chest", &[("count", &(chest.used()))]),
                            25.,
                            GOLD,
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
                q.spawn(panel(438.))
                    .with_children(|r| self.sidebar(r, stats, m, icons));
            }
            q.spawn(panel(544.)).with_children(|r| {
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
                        25.,
                        GOLD,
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
                                cell(active, 46., 46.),
                                Button,
                                Action::Pick(b),
                                Accent(active),
                            ))
                            .with_children(|t| {
                                self.sprite(t, icons, b, 36.);
                            });
                        }
                    });
                } else {
                    self.text(r, self.locale.text("inventory.click"), 16., CREAM);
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
    let state = (!session.menu && (!cursor.visible || (session.slot == 0 && s.creative)))
        .then_some(BarState(s.pack.0[0], s.selected, s.creative, s.gear));
    if *last == state && !locale.is_changed() {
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
            if !s.creative && s.gear.protection() > 0 {
                p.spawn((
                    Node {
                        padding: UiRect::axes(px(8), px(4)),
                        column_gap: px(4),
                        ..row()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.82)),
                    BorderRadius::all(px(10)),
                ))
                .with_children(|q| {
                    for i in 0..4 {
                        if s.gear.clothes[i] || s.gear.outer[i].is_some() {
                            ui.sprite(
                                q,
                                &icons,
                                s.gear
                                    .equipped(i + 4)
                                    .or_else(|| s.gear.equipped(i))
                                    .unwrap(),
                                26.,
                            );
                        }
                    }
                    ui.text(q, format!(" {}%", s.gear.protection()), 16., CREAM);
                });
            }
            p.spawn((
                Node {
                    padding: UiRect::axes(px(16), px(6)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.84)),
                BorderRadius::all(px(10)),
            ))
            .with_children(|q| {
                ui.text(
                    q,
                    if let Some((i, c)) = s.held() {
                        format!(
                            "{}  ·  {}  ·  {}/{}",
                            locale.text(&crate::game::tool(i).key),
                            locale.text(if c.basic { "tool.crude" } else { "tool.rock" }),
                            c.left,
                            c.max()
                        )
                    } else {
                        locale
                            .text(s.at(s.selected).map_or("inventory.empty", Block::name_key))
                            .to_owned()
                    },
                    17.,
                    CREAM,
                )
            });
            p.spawn((
                Node {
                    padding: UiRect::all(px(8)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.86)),
                BorderRadius::all(px(18)),
                BorderColor::all(Color::srgb_u8(132, 119, 90)),
            ))
            .with_children(|q| ui.slots(q, s, &icons, 0, None, &s.pack.0[0]));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clothes_and_armor_have_distinct_drag_targets() {
        let mut menu = Menu::default();
        let mut s = Session::default();
        s.stats.pack.insert(Block::Tunic, 1);
        s.stats.pack.insert(Block::WoodChest, 1);
        menu.item(&mut s, 0, false, false);
        menu.item(&mut s, EQUIP + 5, false, false);
        assert_eq!(s.stats.at(0), Some(Block::Tunic));
        menu.item(&mut s, 0, false, true);
        menu.item(&mut s, 1, false, false);
        menu.item(&mut s, EQUIP + 5, false, false);
        assert_eq!(s.stats.gear.protection(), 13);
        menu.item(&mut s, EQUIP + 1, false, false);
        menu.item(&mut s, 15, false, false);
        assert_eq!(s.stats.gear.protection(), 10);
        assert_eq!(s.stats.at(15), Some(Block::Tunic));
    }
    #[test]
    fn right_click_half_place_one_and_quick_return() {
        let mut m = Menu::default();
        let mut s = Session::default();
        s.stats.pack.insert(Block::Dirt, 11);
        m.item(&mut s, 0, true, false);
        m.item(&mut s, 9, true, false);
        m.item(&mut s, 10, false, false);
        assert_eq!(s.stats.pack.get(9).unwrap().count, 1);
        assert_eq!(s.stats.pack.get(10).unwrap().count, 5);
        m.item(&mut s, 10, false, true);
        assert_eq!(s.stats.pack.get(0).unwrap().count, 10);
        assert_eq!(s.stats.pack.count(Block::Dirt), 11);
    }
    #[test]
    fn creative_catalog_covers_every_world_block() {
        let mut s = Session::default();
        s.stats.creative = true;
        let mut menu = Menu::default();
        let mut count = 0;
        for (i, b) in Block::ALL.into_iter().enumerate() {
            assert_eq!(i, b as usize);
            if !b.catalog() {
                continue;
            }
            count += 1;
            menu.picked = Some(Pick::Catalog(b));
            menu.item(&mut s, 0, false, false);
            assert_eq!(s.stats.at(0), Some(b));
            assert!(s.stats.pack.valid());
        }
        assert_eq!(count, 20);
    }
    #[test]
    fn survival_cannot_spawn_catalog_items() {
        let mut m = Menu {
            picked: Some(Pick::Catalog(Block::Stone)),
            ..default()
        };
        let mut s = Session::default();
        m.item(&mut s, 0, false, false);
        assert_eq!(s.stats.at(0), None);
    }
}
