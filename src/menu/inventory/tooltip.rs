//! A single pointer-transparent overlay follows the cursor without rebuilding
//! the inventory or intercepting click, split and drag interactions.
use super::{
    workshop::{Ingredient, recipe},
    *,
};
use crate::{game::camp, theme};
const WIDTH_PX: f32 = 268.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hover {
    Stack(Stack),
    Cost(Ingredient),
}

#[derive(Component, Default)]
pub struct Tooltip {
    shown: Option<Hover>,
    height: f32,
}

pub(super) fn overlay(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Tooltip::default(),
        GlobalZIndex(70),
        FocusPolicy::Pass,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: px(WIDTH_PX),
            padding: UiRect::all(px(14)),
            border: UiRect::all(px(1)),
            align_items: AlignItems::Start,
            ..column(6.)
        },
        BackgroundColor(Color::srgba_u8(9, 17, 30, 250)),
        BorderRadius::all(px(11)),
        BorderColor::all(theme::FOCUS.with_alpha(0.65)),
        BoxShadow::new(Color::BLACK.with_alpha(0.55), px(0), px(5), px(1), px(14)),
    ));
}

fn inspect(menu: &Menu, s: &Session, a: Action) -> Option<Stack> {
    match a {
        Action::Belt(i) => menu.stack(s, i),
        Action::Make(job) => Some(recipe(job).0),
        Action::Pick(block) => Some(Stack {
            block,
            count: 1,
            condition: None,
        }),
        Action::Fire(camp::Action::Add(block)) => Some(Stack {
            block,
            count: s.stats.pack.count(block).min(255) as u8,
            condition: None,
        }),
        _ => None,
    }
}

type Field = (&'static str, String, Color);
fn properties(item: Stack, stats: &Stats, locale: &Locale) -> Vec<Field> {
    let b = item.block;
    let mut lines = Vec::new();
    if let Some((i, condition)) = b.tool_index().zip(item.condition) {
        let strike = stats.attack(Some((i, condition.basic)));
        lines.extend([
            (
                "tool.damage",
                strike.damage.to_string(),
                Color::srgb_u8(255, 169, 123),
            ),
            ("tool.speed", locale.decimal(1. / strike.seconds, 2), CREAM),
            (
                "tool.interval",
                format!("{} s", locale.decimal(strike.seconds, 2)),
                CREAM,
            ),
            (
                "tool.dps",
                locale.decimal(f32::from(strike.damage) / strike.seconds, 1),
                theme::FOCUS,
            ),
            (
                "tool.life",
                format!("{} / {}", condition.left, condition.max()),
                if condition.left <= condition.max() / 4 {
                    theme::DANGER
                } else {
                    GOLD
                },
            ),
        ]);
    } else if b.backpack() {
        lines.push((
            "inventory.slots",
            format!(
                "+{}",
                if b == Block::SmallBackpack {
                    WIDTH
                } else {
                    WIDTH * 2
                }
            ),
            theme::FOCUS,
        ));
    } else if b.chest() {
        lines.push((
            "inventory.slots",
            crate::pack::Chest::new(b).capacity().to_string(),
            GOLD,
        ));
    } else if let Some((layer, _)) = b.garment() {
        lines.push((
            "inventory.protection",
            format!("+{}%", layer.protection()),
            theme::FOCUS,
        ));
    } else if let Some((food, water)) = Stats::nutrition(b) {
        for (key, n, color) in [
            ("hud.satiety", food, GOLD),
            ("hud.water", water, Color::srgb_u8(118, 208, 255)),
        ] {
            if n > 0. {
                lines.push((key, format!("+{}", locale.decimal(n as f32, 0)), color));
            }
        }
    } else if let Some(result) = camp::cookable(b) {
        lines.push((
            "camp.after",
            locale.text(result.name_key()).to_owned(),
            GOLD,
        ));
        for kind in [Block::Campfire, Block::Hearth] {
            lines.push((
                kind.name_key(),
                format!("{:.0} s", camp::time_at(kind, b)),
                CREAM,
            ));
        }
    } else if b.fire() {
        lines.extend([
            ("camp.capacity", format!("{:.0} s", camp::capacity(b)), GOLD),
            (
                "camp.meat_time",
                format!("{:.0} s", camp::time_at(b, Block::FoxMeat)),
                CREAM,
            ),
            (
                "camp.fish_time",
                format!("{:.0} s", camp::time_at(b, Block::RawPerch)),
                CREAM,
            ),
        ]);
    } else if let Some(t) = camp::fuel(b) {
        lines.push(("camp.fuel", format!("{t:.0} s"), GOLD));
    }
    if item.count > 1 {
        lines.push(("inventory.units", item.count.to_string(), CREAM));
    }
    lines
}

fn location(cursor: Vec2, screen: Vec2, height: f32) -> Vec2 {
    let side = |position: f32, space: f32, size: f32| {
        let after = position + 17.;
        let before = position - size - 13.;
        (if after + size + 8. <= space {
            after
        } else {
            before
        })
        .clamp(8., (space - size - 8.).max(8.))
    };
    Vec2::new(
        side(cursor.x, screen.x, WIDTH_PX),
        side(cursor.y, screen.y, height),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn show_tooltip(
    mut commands: Commands,
    tip: Option<Single<(Entity, &mut Tooltip, &mut Node, &mut Visibility)>>,
    buttons: Query<(&Interaction, &Action, &UiGlobalTransform)>,
    preview: Option<Res<crate::smoke::PreviewSlot>>,
    costs: Query<(&Interaction, &Ingredient)>,
    menu: Res<Menu>,
    s: Res<Session>,
    locale: Res<Locale>,
    assets: Res<AssetServer>,
    icons: Res<Icons>,
    window: Single<&Window>,
    scale: Res<UiScale>,
) {
    let Some(tip) = tip else { return };
    let (id, mut state, mut node, mut visible) = tip.into_inner();
    let hover = || {
        costs
            .iter()
            .find(|(i, _)| **i == Interaction::Hovered)
            .map(|(_, i)| Hover::Cost(*i))
            .or_else(|| {
                buttons.iter().find_map(|(i, &a, _)| {
                    if *i != Interaction::Hovered {
                        return None;
                    }
                    inspect(&menu, &s, a).map(Hover::Stack)
                })
            })
    };
    let pointer = window
        .cursor_position()
        .filter(|_| window.focused && menu.drag.is_none() && menu.picked.is_none());
    let simulated = preview.and_then(|slot| {
        let (_, action, tf) = buttons
            .iter()
            .find(|(_, a, _)| matches!(a,Action::Belt(i) if *i==slot.0))?;
        Some((
            tf.translation / (scale.0 * window.scale_factor()),
            Hover::Stack(inspect(&menu, &s, *action)?),
        ))
    });
    let Some((pos, hovered)) =
        simulated.or_else(|| pointer.and_then(|pos| Some((pos / scale.0, hover()?))))
    else {
        visible.set_if_neq(Visibility::Hidden);
        return;
    };
    visible.set_if_neq(Visibility::Inherited);
    if state.shown != Some(hovered) {
        let style = Style {
            locale: &locale,
            assets: &assets,
            font: assets.load("ui/menu/Lato-Bold.ttf"),
            portrait_image: default(),
            select: None,
        };
        let (name, icon, fields) = match hovered {
            Hover::Stack(stack) => {
                let b = stack.block;
                let mut name = locale.text(b.name_key()).to_owned();
                if let Some(c) = stack.condition {
                    name.push_str(" · ");
                    name.push_str(locale.text(if c.basic { "tool.crude" } else { "tool.rock" }));
                }
                (
                    name,
                    icons.item(b, stack.condition.is_some_and(|c| c.basic)),
                    properties(stack, &s.stats, &locale),
                )
            }
            Hover::Cost(ingredient) => {
                let (have, need) = ingredient.amount(&s.stats);
                let tint = if have >= u32::from(need) {
                    CREAM
                } else {
                    theme::DANGER
                };
                (
                    locale.text(ingredient.name()).to_string(),
                    ingredient.icon(&icons),
                    vec![
                        ("inventory.available", have.to_string(), tint),
                        ("inventory.required", need.to_string(), CREAM),
                    ],
                )
            }
        };
        state.height = 83. + fields.len() as f32 * 27.;
        state.shown = Some(hovered);
        commands
            .entity(id)
            .despawn_related::<Children>()
            .with_children(|q| {
                q.spawn((
                    Node {
                        width: percent(100),
                        ..row()
                    },
                    FocusPolicy::Pass,
                ))
                .with_children(|title| {
                    title.spawn((
                        ImageNode::new(icon),
                        Node {
                            flex_shrink: 0.,
                            ..crate::hud::square(34.)
                        },
                        FocusPolicy::Pass,
                    ));
                    style.text(title, name, 17., GOLD);
                });
                if !fields.is_empty() {
                    divider(q);
                }
                for (key, value, tint) in fields {
                    q.spawn((
                        Node {
                            width: percent(100),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row()
                        },
                        FocusPolicy::Pass,
                    ))
                    .with_children(|line| {
                        style.text(line, locale.text(key), 15., theme::MUTED);
                        style.text(line, value, 15., tint);
                    });
                }
            });
    }
    let position = location(pos, window.size() / scale.0, state.height);
    if node.left != px(position.x) || node.top != px(position.y) {
        node.left = px(position.x);
        node.top = px(position.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_real_wear_in_chest_and_preview_new_tool_without_spending() {
        let mut s = Session::default();
        let pos = IVec3::X;
        let menu = Menu {
            chest: Some(pos),
            ..default()
        };
        let original = Stack::tool(1, true, 3);
        s.chests.entry(pos).or_default().0[0][1] = Some(original);
        let axe = inspect(&menu, &s, Action::Belt(CHEST_START + 1)).unwrap();
        assert_eq!(axe, original);
        assert!(inspect(&menu, &s, Action::Belt(CHEST_START)).is_none());
        let new = inspect(&menu, &s, Action::Make(Job::Forge(1, false))).unwrap();
        assert_eq!(new.condition.unwrap().left, 96);
        let locale = Locale::read(Language::Pl);
        let fields = properties(axe, &s.stats, &locale);
        assert!(
            fields
                .iter()
                .any(|(k, v, _)| *k == "tool.life" && v == "3 / 12")
        );
        assert!(fields.iter().any(|(k, v, _)| *k == "tool.damage"
            && v == &s.stats.attack(Some((1, true))).damage.to_string()));
        assert_eq!(s.chests[&pos].0[0][1], Some(original));
    }

    #[test]
    fn meal_stats_match_consumption_and_omit_empty_effects() {
        let locale = Locale::read(Language::En);
        for b in [
            Block::Roast,
            Block::Raspberry,
            Block::TrailMeal,
            Block::FullWaterskin,
        ] {
            let item = Stack {
                block: b,
                count: 1,
                condition: None,
            };
            let fields = properties(item, &Stats::default(), &locale);
            let (food, water) = Stats::nutrition(b).unwrap();
            assert_eq!(fields.iter().any(|f| f.0 == "hud.satiety"), food > 0.);
            assert_eq!(fields.iter().any(|f| f.0 == "hud.water"), water > 0.);
        }
    }

    #[test]
    fn tooltip_stays_on_screen() {
        let screen = Vec2::new(1150., 624.);
        for p in [
            Vec2::ZERO,
            screen,
            screen * Vec2::Y,
            screen * Vec2::X,
            screen / 2.,
        ] {
            let pos = location(p, screen, 230.);
            assert!(pos.cmpge(Vec2::ZERO).all());
            assert!((pos + Vec2::new(WIDTH_PX, 230.)).cmple(screen).all());
        }
    }
}
