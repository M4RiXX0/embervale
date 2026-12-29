//! Character badge and three separate survival meters.
use crate::{avatar::Look, game::Session, menu::Menu};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const HEAD_SIZE: usize = 64;

#[derive(Component)]
pub struct Panel;

#[derive(Clone, Copy, PartialEq)]
struct Values {
    level: u32,
    hp: u32,
    max_hp: u32,
    mp: u32,
    max_mp: u32,
    stamina: u32,
    max_stamina: u32,
}

#[derive(Default)]
pub struct DisplayCache {
    last: Option<Values>,
    head: Option<(Look, Handle<Image>)>,
}

fn color(rgb: u32) -> [u8; 4] {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

/// Orthographic front view of the same cuboids used by the rotating model.
pub(crate) fn head_image(look: Look) -> Image {
    let mut data = vec![0; HEAD_SIZE * HEAD_SIZE * 4];
    let mut depth = [f32::NEG_INFINITY; HEAD_SIZE * HEAD_SIZE];
    let scale = match look.race {
        crate::avatar::Race::Elf | crate::avatar::Race::Dusk => 4.,
        _ => 5.,
    };
    let pixel = |v: f32| {
        (HEAD_SIZE as f32 * 0.5 + v * scale)
            .round()
            .clamp(0., HEAD_SIZE as f32) as usize
    };
    look.head(None, |rgb, [x, y, z], [w, h, d]| {
        let front = z + d * 0.5;
        let rgba = color(rgb);
        for row in pixel(-y - h * 0.5)..pixel(-y + h * 0.5) {
            for col in pixel(x - w * 0.5)..pixel(x + w * 0.5) {
                let i = row * HEAD_SIZE + col;
                if front >= depth[i] {
                    depth[i] = front;
                    data[i * 4..i * 4 + 4].copy_from_slice(&rgba);
                }
            }
        }
    });
    let mut image = Image::new_fill(
        Extent3d {
            width: HEAD_SIZE as u32,
            height: HEAD_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.data = Some(data);
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}

fn text(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    value: impl Into<String>,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(value),
        TextFont {
            font: font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::ONE,
            color: Color::BLACK,
        },
    ));
}

const PANEL_BG: Color = Color::srgba(0.025, 0.085, 0.19, 0.84);
const RIM: Color = Color::srgba(0.33, 0.53, 0.78, 0.55);

fn bar(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    width: f32,
    symbol: Handle<Image>,
    value: u32,
    max: u32,
    fill: Color,
) {
    parent
        .spawn((
            Node {
                width: px(width),
                height: px(32),
                padding: UiRect::horizontal(px(10)),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                column_gap: px(9),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(RIM),
            BorderRadius::all(px(13)),
        ))
        .with_children(|row| {
            row.spawn((
                ImageNode::new(symbol),
                Node {
                    width: px(23),
                    height: px(23),
                    ..default()
                },
            ));

            let fraction = (value as f32 / max.max(1) as f32).clamp(0., 1.);
            row.spawn((
                Node {
                    position_type: PositionType::Relative,
                    flex_grow: 1.,
                    height: px(17),
                    border: UiRect::all(px(1)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.045, 0.075, 0.94)),
                BorderColor::all(Color::srgba(0.16, 0.23, 0.34, 0.95)),
                BorderRadius::all(px(11)),
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        bottom: px(0),
                        width: percent(fraction * 100.),
                        ..default()
                    },
                    BackgroundColor(fill),
                    BorderRadius::all(px(10)),
                ));
            });
            row.spawn(Node {
                width: px(67),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|label| {
                text(label, font, format!("{value} / {max}"), 16., Color::WHITE);
            });
        });
}

pub fn update(
    mut commands: Commands,
    state: (Res<Session>, Res<Menu>, Single<&CursorOptions>),
    locale: Res<crate::i18n::Locale>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<Panel>>,
    mut cache: Local<DisplayCache>,
) {
    let (session, menu, cursor) = state;
    let stats = &session.stats;
    let next = (!menu.hide_hud && !session.menu && !cursor.visible && !stats.creative).then(|| {
        let pools = stats.pools();
        let max_stamina = stats.max_stamina().round() as u32;
        Values {
            level: stats.level(),
            hp: stats.hp,
            max_hp: pools.hp,
            mp: stats.mana.0.floor() as u32,
            max_mp: pools.mp,
            stamina: stats.training.stamina.ceil().max(0.) as u32,
            max_stamina,
        }
    });

    if next == cache.last
        && (next.is_none()
            || (!locale.is_changed()
                && cache
                    .head
                    .as_ref()
                    .is_some_and(|(look, _)| *look == menu.look)))
    {
        return;
    }
    cache.last = next;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let Some(values) = next else { return };

    if cache
        .head
        .as_ref()
        .is_none_or(|(look, _)| *look != menu.look)
    {
        cache.head = Some((menu.look, images.add(head_image(menu.look))));
    }
    let portrait = cache.head.as_ref().unwrap().1.clone();
    let font = assets.load("ui/menu/Lato-Bold.ttf");

    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                top: px(18),
                height: px(100),
                column_gap: px(2),
                ..default()
            },
        ))
        .with_children(|hud| {
            hud.spawn((
                Node {
                    width: px(170),
                    height: percent(100),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::right(px(5)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
                BorderColor::all(RIM),
                BorderRadius::new(px(50), px(13), px(13), px(50)),
            ))
            .with_children(|panel| {
                panel
                    .spawn((
                        Node {
                            width: px(98),
                            height: px(98),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(px(3)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.025, 0.045, 0.075, 0.98)),
                        BorderColor::all(Color::srgba(0.19, 0.34, 0.53, 0.98)),
                        BorderRadius::all(percent(50)),
                    ))
                    .with_children(|frame| {
                        frame.spawn((
                            ImageNode::new(portrait),
                            Node {
                                width: px(76),
                                height: px(76),
                                ..default()
                            },
                            BorderRadius::all(percent(50)),
                        ));
                    });

                panel
                    .spawn(Node {
                        width: px(62),
                        height: px(82),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: px(1),
                        ..default()
                    })
                    .with_children(|level| {
                        text(
                            level,
                            &font,
                            locale.text("hud.level"),
                            16.,
                            Color::srgb_u8(181, 205, 235),
                        );
                        text(level, &font, values.level.to_string(), 38., Color::WHITE);
                    });
            });

            hud.spawn(Node {
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|bars| {
                bar(
                    bars,
                    &font,
                    316.,
                    assets.load("ui/hud/heart.png"),
                    values.hp,
                    values.max_hp,
                    Color::srgb_u8(224, 47, 65),
                );
                bar(
                    bars,
                    &font,
                    295.,
                    assets.load("ui/hud/crystal.png"),
                    values.mp,
                    values.max_mp,
                    Color::srgb_u8(24, 151, 231),
                );
                bar(
                    bars,
                    &font,
                    274.,
                    assets.load("ui/hud/bolt.png"),
                    values.stamina,
                    values.max_stamina,
                    Color::srgb_u8(239, 184, 43),
                );
            });
        });
}

#[cfg(test)]
mod tests {
    #[test]
    fn portrait_reflects_each_style() {
        for (i, (_, choices)) in crate::avatar::FEATURES.iter().enumerate() {
            let mut portraits = std::collections::HashSet::new();
            for (choice, label) in choices.iter().enumerate() {
                let mut look = super::Look::default();
                look.styles[i] = choice;
                assert!(
                    portraits.insert(super::head_image(look).data.unwrap()),
                    "{label}"
                );
            }
        }
    }

    #[test]
    fn bar_fraction_is_bounded_and_handles_empty_pools() {
        let fraction = |value: u32, max: u32| (value as f32 / max.max(1) as f32).clamp(0., 1.);
        assert_eq!(fraction(0, 100), 0.);
        assert_eq!(fraction(50, 100), 0.5);
        assert_eq!(fraction(200, 100), 1.);
        assert_eq!(fraction(10, 0), 1.);
    }
}
