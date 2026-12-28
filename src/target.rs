use crate::{
    game::{Session, tool},
    world::{Block, Settings, World},
};
use bevy::{prelude::*, window::CursorOptions};

#[derive(Resource, Default)]
pub struct Aim(pub Option<(IVec3, Block)>, pub Option<(usize, u8)>);
#[derive(Component)]
pub struct Caption;
#[derive(Component)]
pub struct Header;
#[derive(Component)]
pub struct Gauge;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hint {
    Chest(usize),
    Timber(u8, u8),
    Down(u8, bool),
    CreativeDown,

    Crop(u8),
    Plant,
    Block(Block, Option<(usize, u8)>),
}
fn hint(session: &Session, settings: Settings, hit: IVec3, block: Block) -> Hint {
    if block == Block::Tuft
        && let Some(n) = settings
            .canonical(hit)
            .and_then(|p| session.stats.remaining(p))
    {
        return Hint::Crop(n);
    }
    if !session.stats.creative
        && session.stats.at(session.stats.selected) == Some(Block::Tuft)
        && matches!(block, Block::Grass | Block::Dirt)
    {
        return Hint::Plant;
    }
    if block == Block::Chest {
        let used = settings
            .canonical(hit)
            .and_then(|pos| session.chests.get(&pos))
            .map_or(0, |c| c.used());
        return Hint::Chest(used);
    }
    let tool = session
        .stats
        .tool(block)
        .map(|i| (i, session.stats.uses(i)));
    Hint::Block(block, tool)
}
pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            Header,
            Node {
                position_type: PositionType::Absolute,
                top: px(14),
                width: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                Caption,
                Visibility::Hidden,
                Text::new(""),
                TextColor(Color::srgb_u8(255, 244, 208)),
                TextFont {
                    font: assets.load("ui/menu/Lato-Bold.ttf"),
                    font_size: 16.,
                    ..default()
                },
                Node {
                    padding: UiRect::axes(px(16), px(9)),
                    border: UiRect::all(px(1)),
                    max_width: px(360),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.76)),
                BorderRadius::all(px(12)),
                BorderColor::all(Color::srgb_u8(194, 157, 94)),
                TextLayout::new_with_justify(Justify::Center),
            ));
        });
    commands
        .spawn((
            Gauge,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                margin: UiRect {
                    left: px(-46),
                    top: px(25),
                    ..default()
                },
                width: px(92),
                height: px(9),
                padding: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.9)),
            BorderRadius::all(px(5)),
        ))
        .with_children(|q| {
            q.spawn((
                Progress,
                Node {
                    width: percent(0),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(255, 196, 84)),
                BorderRadius::all(px(3)),
            ));
        });
}
#[derive(Component)]
pub struct Progress;
#[allow(clippy::too_many_arguments)]
pub fn update(
    locale: Res<crate::i18n::Locale>,
    state: (Res<Session>, Res<World>, Res<Aim>),
    cursor: Single<&CursorOptions>,
    keys: Res<crate::Controls>,
    input: Res<ButtonInput<KeyCode>>,
    mut previous: Local<Option<Hint>>,
    mut caption: Single<(&mut Text, &mut Visibility), With<Caption>>,
    mut gauge: Single<&mut Visibility, (With<Gauge>, Without<Caption>)>,
    mut fill: Single<&mut Node, With<Progress>>,
    mut header: Single<&mut Node, (With<Header>, Without<Progress>)>,
    window: Single<&Window>,
) {
    let (session, world, aim) = state;
    let top = px(if !session.stats.creative && window.width() < 1260. {
        128.
    } else {
        14.
    });
    if header.top != top {
        header.top = top;
    }
    let target = aim
        .1
        .filter(|_| !session.menu && !cursor.visible)
        .map(|(_, n)| {
            if session.stats.creative {
                Hint::CreativeDown
            } else {
                Hint::Down(n, session.stats.uses(1) > 0)
            }
        })
        .or_else(|| {
            aim.0
                .filter(|_| !session.menu && !cursor.visible)
                .map(|(p, b)| {
                    if b.log()
                        && !session.stats.creative
                        && session.stats.uses(1) > 0
                        && !keys.down(&input, crate::Key::Crouch)
                        && let Some(n) = world.timber(p)
                    {
                        Hint::Timber(n, session.stats.uses(1))
                    } else {
                        hint(&session, world.settings, p, b)
                    }
                })
        });
    if target != *previous || locale.is_changed() || keys.is_changed() {
        *previous = target;
        let (text, visible) = &mut *caption;
        **visible = if target.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        text.0 = match target {
            Some(Hint::CreativeDown) => locale.text("hint.down_creative").into(),
            Some(Hint::Down(n, true)) => locale.format("hint.down", &[("n", &n)]),
            Some(Hint::Down(_, false)) => locale.text("hint.down_axe").into(),
            Some(Hint::Timber(n, left)) => locale.format(
                "hint.timber",
                &[
                    ("n", &n),
                    ("left", &left),
                    ("key", &keys.label(crate::Key::Crouch, &locale)),
                ],
            ),
            Some(Hint::Crop(0)) => locale.text("hint.ripe").into(),
            Some(Hint::Crop(n)) => locale.format("hint.crop", &[("n", &(n))]),
            Some(Hint::Plant) => locale.text("hint.plant").into(),
            Some(Hint::Chest(n)) => locale.format("hint.chest", &[("n", &(n))]),
            Some(Hint::Block(b, Some((i, n)))) => locale.format(
                "hint.uses",
                &[
                    ("item", &(locale.text(b.name_key()))),
                    ("tool", &(locale.text(&tool(i).key))),
                    ("n", &(n)),
                ],
            ),
            Some(Hint::Block(b, None)) if !session.stats.can_mine(b) => locale.format(
                "hint.requires",
                &[
                    ("item", &(locale.text(b.name_key()))),
                    (
                        "tool",
                        &(locale.text(&tool(crate::game::Stats::required(b).unwrap()).key)),
                    ),
                    ("key", &(keys.label(crate::Key::Bag, &locale))),
                ],
            ),
            Some(Hint::Block(b, None)) if b.gather() => {
                locale.format("hint.gather", &[("item", &(locale.text(b.name_key())))])
            }
            Some(Hint::Block(b, None)) => locale.text(b.name_key()).into(),
            None => String::new(),
        };
    }
    if target.is_some()
        && let Some((_, fraction)) = session.mining
    {
        gauge.set_if_neq(Visibility::Inherited);
        fill.width = percent(100. * fraction);
    } else {
        gauge.set_if_neq(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chest_hint_across_world_boundary() {
        let mut s = Session::default();
        let settings = Settings {
            radius: 16,
            wrap: true,
        };
        s.chests.entry(IVec3::new(-16, 2, 15)).or_default().0[1][0] = Some(crate::pack::Stack {
            condition: None,
            block: Block::Stone,
            count: 18,
        });
        assert_eq!(
            hint(&s, settings, IVec3::new(16, 2, -17), Block::Chest),
            Hint::Chest(1)
        );
    }
}
