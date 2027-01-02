use crate::{
    game::Session,
    world::{Block, Settings, World},
};
use bevy::{prelude::*, window::CursorOptions};

#[derive(Resource, Default, serde::Serialize, serde::Deserialize, Clone)]
pub struct Aim(pub Option<(IVec3, Block)>, pub Option<(usize, u8)>);
#[derive(Component)]
pub struct Caption;
#[derive(Component)]
pub struct Thumbnail;
#[derive(Component)]
pub struct Detail;
#[derive(Component)]
pub struct Header;
type HeaderFilter = (With<Header>, Without<Progress>);
#[derive(Component)]
pub struct Gauge;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hint {
    Chest(usize, usize),
    Hearth(crate::game::camp::State),
    Timber(u8),
    Crop(u8),
    Block,
}
fn hint(
    session: &Session,
    settings: Settings,
    sun: &crate::lighting::SolarTime,
    hit: IVec3,
    block: Block,
) -> Hint {
    if block == Block::Tuft
        && let Some(n) = settings
            .canonical(hit)
            .and_then(|p| session.stats.remaining(p, sun))
    {
        return Hint::Crop(n);
    }
    if block.fire() {
        let hearth = settings
            .canonical(hit)
            .and_then(|pos| session.hearths.get(&pos))
            .copied()
            .unwrap_or_default();
        return Hint::Hearth(hearth.state(block));
    }
    if block.chest() {
        let used = settings
            .canonical(hit)
            .and_then(|pos| session.chests.get(&pos))
            .map_or(0, |c| c.used());
        return Hint::Chest(used, crate::pack::Chest::new(block).capacity());
    }
    Hint::Block
}
pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("ui/menu/Lato-Bold.ttf");
    commands
        .spawn((
            Header,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                top: px(18),
                left: px(0),
                right: px(0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|h| {
            h.spawn((
                crate::hud::plate(),
                Node {
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    padding: UiRect::axes(px(14), px(9)),
                    column_gap: px(11),
                    max_width: px(348),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((Thumbnail, ImageNode::default(), crate::hud::square(32.)));
                p.spawn((
                    Caption,
                    Text::default(),
                    TextColor(crate::hud::GOLD),
                    TextFont {
                        font: font.clone(),
                        font_size: 18.,
                        ..default()
                    },
                    Node {
                        min_width: px(0),
                        ..default()
                    },
                ))
                .with_child((
                    Detail,
                    TextSpan::default(),
                    TextColor(Color::srgb_u8(210, 233, 251)),
                    TextFont {
                        font,
                        font_size: 15.,
                        ..default()
                    },
                ));
            });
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
                BackgroundColor(crate::theme::GOLD),
                BorderRadius::all(px(3)),
            ));
        });
}
#[derive(Component)]
pub struct Progress;
#[allow(clippy::too_many_arguments)]
pub fn update(
    locale: Res<crate::i18n::Locale>,
    menu: Res<crate::menu::Menu>,
    state: (
        Res<Session>,
        Res<World>,
        Res<Aim>,
        Res<crate::lighting::SolarTime>,
    ),
    cursor: Single<&CursorOptions>,
    keys: Res<crate::Controls>,
    input: Res<ButtonInput<KeyCode>>,
    icons: Res<crate::menu::Icons>,
    mut previous: Local<Option<(Hint, Block)>>,
    mut caption: Single<&mut Text, With<Caption>>,
    mut detail: Single<&mut TextSpan, With<Detail>>,
    mut image: Single<&mut ImageNode, With<Thumbnail>>,
    mut gauge: Single<&mut Visibility, (With<Gauge>, Without<Header>)>,
    mut fill: Single<&mut Node, With<Progress>>,
    mut header: Single<(&mut Node, &mut Visibility), HeaderFilter>,
    (window, graphics): (Single<&Window>, Res<crate::graphics::Graphics>),
) {
    let (session, world, aim, sun) = state;
    // Keep the whole card clear of the meters.
    let width = window.width() / graphics.hud_scale(window.size());
    let offset = if session.stats.creative {
        0.
    } else {
        (2. * (448. + 174.) - width).max(0.)
    };
    let (layout, visible) = &mut *header;
    let top = px(18.);
    if layout.top != top || layout.left != px(offset) {
        layout.top = top;
        layout.left = px(offset);
    }
    let next = if menu.hide_hud || session.menu || cursor.visible {
        None
    } else if let Some((_, n)) = aim.1 {
        Some((Hint::Timber(n), Block::FallenX))
    } else {
        aim.0.map(|(p, b)| {
            let status = if b.log()
                && !session.stats.creative
                && session.stats.uses(1) > 0
                && !keys.down(&input, crate::Key::Crouch)
                && let Some(n) = world.wood_yield(p)
            {
                Hint::Timber(n)
            } else {
                hint(
                    &session,
                    world.settings,
                    &sun,
                    world.fixture_root(p, b).unwrap_or(p),
                    b,
                )
            };
            (status, b)
        })
    };
    if next != *previous || locale.is_changed() {
        *previous = next;
        visible.set_if_neq(if next.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some((_, b)) = next {
            image.image = icons.0[b as usize].clone();
            caption.0 = locale.text(b.name_key()).to_owned();
        }
        let info: String = match next.map(|(hint, _)| hint) {
            Some(Hint::Timber(0)) => locale.text("hint.down_branches").into(),
            Some(Hint::Timber(n)) => locale.format("hint.timber", &[("n", &n)]),
            Some(Hint::Crop(0)) => locale.text("hint.ripe").into(),
            Some(Hint::Crop(n)) => locale.format("hint.crop", &[("n", &n)]),
            Some(Hint::Hearth(state)) => {
                use crate::game::camp::State;
                match state {
                    State::Cold => locale.text("hint.camp_cold").into(),
                    State::Paused => locale.text("hint.camp_paused").into(),
                    State::Burning(n) => locale.format("hint.camp_lit", &[("n", &n)]),
                    State::Cooking(n, fuel) => {
                        locale.format("hint.camp_cooks", &[("n", &n), ("fuel", &fuel)])
                    }
                    State::Ready(b) => {
                        locale.format("hint.camp_ready", &[("item", &locale.text(b.name_key()))])
                    }
                }
            }
            Some(Hint::Chest(n, max)) => locale.format("hint.chest", &[("n", &n), ("max", &max)]),
            _ => String::new(),
        };
        detail.0 = if info.is_empty() {
            info
        } else {
            format!("\n{info}")
        };
    }
    if next.is_some()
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
            hint(
                &s,
                settings,
                &default(),
                IVec3::new(16, 2, -17),
                Block::Chest
            ),
            Hint::Chest(1, 27)
        );
    }
}
