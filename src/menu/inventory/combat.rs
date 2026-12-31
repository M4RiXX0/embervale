//! Updating this single card leaves the hovered buttons and drag state intact.
use super::*;
use crate::{game, pack::Condition};

#[derive(Component, Default)]
pub struct ToolCard {
    shown: Option<(usize, Condition)>,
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
        Action::Forge(i, basic) => Some((
            i,
            Condition {
                basic,
                left: game::max_tool_durability(basic),
            },
        )),
        _ => None,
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
            preview(&menu, &session, action)
        })
        .or_else(|| match menu.picked {
            Some(Pick::Source(i, _)) => preview(&menu, &session, Action::Belt(i)),
            _ => None,
        })
        .or_else(|| session.stats.held());
    // Changes to the character or language rebuild the inventory in menu::render.
    if !state.is_added() && state.shown == item {
        return;
    }
    state.shown = item;
    let attack = session.stats.attack(item.map(|(i, c)| (i, c.basic)));
    let (kind, name, durability) = match item {
        Some((i, c)) => (
            if c.basic { "tool.crude" } else { "tool.rock" },
            game::tool(i).key.as_str(),
            format!("{} / {}", c.left, c.max()),
        ),
        None => ("rpg.combat", "tool.fist", "—".into()),
    };
    let fields = [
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
    ];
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
    let (j, crafted) = preview(&menu, &s, Action::Forge(1, false)).unwrap();
    assert_eq!((i, used.basic, used.left), (1, true, 3));
    assert_eq!((j, crafted.basic, crafted.left), (1, false, 96));
    assert!(preview(&menu, &s, Action::Belt(10)).is_none());
    assert_eq!(s.stats.pack.get(9).unwrap().condition, Some(used));
}
