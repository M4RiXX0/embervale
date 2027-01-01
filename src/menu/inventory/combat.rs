//! Updating this single card leaves the hovered buttons and drag state intact.
use super::*;
use crate::{game, pack::Condition};

#[derive(Component, Default)]
pub struct ToolCard {
    shown: Option<Inspection>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Inspection {
    Tool(usize, Condition),
    Supply(Block),
}

pub(super) fn card(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        ToolCard::default(),
        Node {
            width: px(490),
            height: px(66),
            padding: UiRect::horizontal(px(13)),
            border: UiRect::all(px(1)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        BackgroundColor(Color::srgb_u8(14, 32, 55)),
        BorderColor::all(crate::theme::LINE),
        BorderRadius::all(px(8)),
    ));
}

fn preview(menu: &Menu, session: &Session, action: Action) -> Option<(usize, Condition)> {
    match action {
        Action::Belt(i) => {
            let item = menu.stack(session, i)?;
            Some((item.block.tool_index()?, item.condition?))
        }
        Action::Make(Job::Forge(i, basic)) => Some((
            i,
            Condition {
                basic,
                left: game::max_tool_durability(basic),
            },
        )),
        _ => None,
    }
}

fn inspect(menu: &Menu, session: &Session, action: Action) -> Option<Inspection> {
    if let Some((index, c)) = preview(menu, session, action) {
        return Some(Inspection::Tool(index, c));
    }
    let item = match action {
        Action::Belt(i) => menu.stack(session, i)?.block,
        Action::Make(Job::Camp(i)) => game::camp::recipes().get(i)?.output,
        _ => return None,
    };
    (item.food()
        || item.waterskin()
        || item == Block::Hearth
        || game::camp::cookable(item).is_some()
        || game::camp::fuel(item).is_some())
    .then_some(Inspection::Supply(item))
}

type Field = (&'static str, String, Color);

fn supplies(item: Block, locale: &Locale) -> Vec<Field> {
    use game::camp;
    let name = locale.text(item.name_key()).to_owned();
    let time = |key, t: f32| (key, format!("{} s", locale.decimal(t, 0)), CREAM);
    let water = Color::srgb_u8(115, 214, 255);
    if item == Block::Hearth {
        vec![
            ("inventory.camp", name, GOLD),
            time("camp.capacity", camp::capacity()),
            ("camp.use", locale.text("camp.light").to_owned(), CREAM),
        ]
    } else if let Some(dish) = camp::cookable(item) {
        vec![
            ("camp.ingredient", name, GOLD),
            time("camp.cooking", camp::cook_time(item)),
            ("camp.after", locale.text(dish.name_key()).to_owned(), CREAM),
        ]
    } else if let Some(t) = camp::fuel(item) {
        vec![("camp.fuel", name, GOLD), time("camp.duration", t)]
    } else if item == Block::Waterskin {
        vec![
            ("camp.skin", name, GOLD),
            ("camp.use", locale.text("camp.fill").to_owned(), water),
        ]
    } else {
        let (food, hydration) = Stats::nutrition(item).expect("meal or full waterskin");
        let mut fields = vec![(
            if item.waterskin() {
                "camp.skin"
            } else {
                "camp.food"
            },
            name,
            GOLD,
        )];
        if food > 0. {
            fields.push((
                "hud.satiety",
                format!("+{}", locale.decimal(food as f32, 0)),
                Color::srgb_u8(160, 226, 122),
            ));
        }
        if hydration > 0. {
            fields.push((
                "hud.water",
                format!("+{}", locale.decimal(hydration as f32, 0)),
                water,
            ));
        }
        let hint = if item.waterskin() {
            "camp.sip"
        } else {
            "biome.eat"
        };
        fields.push(("camp.use", locale.text(hint).to_owned(), CREAM));
        fields
    }
}

pub fn tool_details(
    mut commands: Commands,
    card: Option<Single<(Entity, &mut ToolCard)>>,
    buttons: Query<(&Interaction, &Action)>,
    menu: Res<Menu>,
    session: Res<Session>,
    locale: Res<Locale>,
    assets: Res<AssetServer>,
) {
    let Some(card) = card else {
        return;
    };
    let (id, mut state) = card.into_inner();
    let item = buttons
        .iter()
        .find_map(|(interaction, &action)| {
            if *interaction == Interaction::None {
                return None;
            }
            inspect(&menu, &session, action)
        })
        .or_else(|| match menu.picked {
            Some(Pick::Source(i, _)) => inspect(&menu, &session, Action::Belt(i)),
            _ => None,
        })
        .or_else(|| inspect(&menu, &session, Action::Belt(session.stats.selected)));
    // Changes to the character or language rebuild the inventory in menu::render.
    if !state.is_added() && state.shown == item {
        return;
    }
    state.shown = item;
    let fields = if let Some(Inspection::Supply(item)) = item {
        supplies(item, &locale)
    } else {
        let item = match item {
            Some(Inspection::Tool(i, c)) => Some((i, c)),
            _ => None,
        };
        let attack = session.stats.attack(item.map(|(i, c)| (i, c.basic)));
        let (kind, name, durability) = match item {
            Some((i, c)) => (
                if c.basic { "tool.crude" } else { "tool.rock" },
                game::tool(i).key.as_str(),
                format!("{} / {}", c.left, c.max()),
            ),
            None => ("rpg.combat", "tool.fist", "—".into()),
        };
        vec![
            (kind, locale.text(name).to_owned(), GOLD),
            (
                "tool.damage",
                attack.damage.to_string(),
                Color::srgb_u8(255, 169, 123),
            ),
            (
                "tool.interval",
                format!("{} s", locale.decimal(attack.seconds, 2)),
                CREAM,
            ),
            (
                "tool.dps",
                locale.decimal(attack.damage as f32 / attack.seconds, 1),
                Color::srgb_u8(123, 231, 199),
            ),
            ("tool.life", durability, CREAM),
        ]
    };
    let font = assets.load::<Font>("ui/menu/Lato-Bold.ttf");
    commands
        .entity(id)
        .despawn_related::<Children>()
        .with_children(|row| {
            for (key, value, color) in fields {
                row.spawn(column(3.)).with_children(|col| {
                    for (line, size, tint) in [
                        (locale.text(key), 14., Color::srgb_u8(154, 192, 224)),
                        (&value, 19., color),
                    ] {
                        col.spawn((
                            Text::new(line),
                            TextFont {
                                font: font.clone(),
                                font_size: size,
                                ..default()
                            },
                            TextColor(tint),
                        ));
                    }
                });
            }
        });
}

#[test]
fn inspecting_tools_distinguishes_tiers_and_never_uses_durability() {
    let mut s = Session::default();
    let menu = Menu::default();
    s.stats.pack.set(9, Some(Stack::tool(1, true, 3)));
    let (i, used) = preview(&menu, &s, Action::Belt(9)).unwrap();
    let (j, crafted) = preview(&menu, &s, Action::Make(Job::Forge(1, false))).unwrap();
    assert_eq!((i, used.basic, used.left), (1, true, 3));
    assert_eq!((j, crafted.basic, crafted.left), (1, false, 96));
    assert!(preview(&menu, &s, Action::Belt(10)).is_none());
    assert_eq!(s.stats.pack.get(9).unwrap().condition, Some(used));
}
