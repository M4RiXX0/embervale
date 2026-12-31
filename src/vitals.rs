//! Character badge and survival meters.
use crate::{
    avatar::Look,
    game::{Needs, Session},
    menu::Menu,
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const HEAD_SIZE: usize = crate::textures::SPRITE;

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
    legacy_terrain: bool,
    satiety: u32,
    hydration: u32,
}

#[derive(Default)]
pub struct DisplayCache {
    last: Option<Values>,
    head: Option<(Look, Option<crate::game::Layer>, Handle<Image>)>,
}

fn color(rgb: u32) -> [u8; 4] {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

/// Orthographic front view of the same cuboids used by the rotating model.
pub(crate) fn head_image(look: Look) -> Image {
    equipped_head(look, default())
}

fn equipped_head(look: Look, gear: crate::game::Gear) -> Image {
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
    let mut atlas = crate::avatar::SkinAtlas::new(look);
    look.head(look.helmet(gear), |surface, rgb, [x, y, z], size| {
        let [w, h, d] = crate::avatar::grid(size);
        let front = z + d * 0.5;
        // The badge omits the torso that normally hides the back of long hair.
        if front < 0. {
            return;
        }
        let rgba = if surface == crate::avatar::Surface::Face {
            [255; 4]
        } else {
            color(rgb)
        };
        for row in pixel(-y - h * 0.5)..pixel(-y + h * 0.5) {
            for col in pixel(x - w * 0.5)..pixel(x + w * 0.5) {
                let i = row * HEAD_SIZE + col;
                if front >= depth[i] {
                    depth[i] = front;
                    let local = Vec2::new(
                        ((col as f32 + 0.5 - HEAD_SIZE as f32 / 2.) / scale - x) / w,
                        ((row as f32 + 0.5 - HEAD_SIZE as f32 / 2.) / scale + y) / h,
                    ) + Vec2::splat(0.5);
                    data[i * 4..i * 4 + 4].copy_from_slice(&atlas.tint(
                        surface,
                        Vec2::new(w, h),
                        local,
                        rgba,
                    ));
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

const PANEL_BG: Color = crate::theme::GLASS;
const RIM: Color = crate::theme::LINE;

fn bar_fraction(value: u32, max: u32) -> f32 {
    (value as f32 / max.max(1) as f32).clamp(0., 1.)
}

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
                height: px(28),
                padding: UiRect::horizontal(px(10)),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                column_gap: px(9),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(RIM),
            BorderRadius::new(px(4), px(11), px(11), px(4)),
        ))
        .with_children(|row| {
            row.spawn((
                ImageNode::new(symbol),
                Node {
                    width: px(21),
                    height: px(21),
                    ..default()
                },
            ));

            let fraction = bar_fraction(value, max);
            row.spawn((
                Node {
                    position_type: PositionType::Relative,
                    flex_grow: 1.,
                    height: px(15),
                    border: UiRect::all(px(1)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.045, 0.075, 0.94)),
                BorderColor::all(Color::srgba(0.16, 0.23, 0.34, 0.95)),
                BorderRadius::all(px(5)),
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
                    BorderRadius::all(px(4)),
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

fn need(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    icon: Handle<Image>,
    title: &str,
    value: u32,
    tint: Color,
) {
    let color = if value < Needs::LOW {
        Color::srgb_u8(255, 103, 84)
    } else {
        tint
    };
    parent
        .spawn((
            Node {
                width: px(130),
                height: px(36),
                padding: UiRect::horizontal(px(6)),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                column_gap: px(5),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(if value < Needs::LOW { color } else { RIM }),
            BorderRadius::all(px(7)),
        ))
        .with_children(|row| {
            row.spawn((ImageNode::new(icon), crate::hud::square(23.)));
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                row_gap: px(2),
                ..default()
            })
            .with_children(|col| {
                col.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|line| {
                    text(line, font, title, 14., Color::WHITE);
                    text(line, font, format!("{value}%"), 14., color);
                });
                col.spawn((
                    Node {
                        height: px(6),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(8, 16, 30)),
                    BorderRadius::all(px(3)),
                ))
                .with_child((
                    Node {
                        width: percent(value as f32),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderRadius::all(px(3)),
                ));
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
            legacy_terrain: stats.legacy_terrain,
            satiety: Needs::percent(stats.needs.satiety),
            hydration: Needs::percent(stats.needs.hydration),
            level: stats.level(),
            hp: stats.hp,
            max_hp: pools.hp,
            mp: stats.mana.0.floor() as u32,
            max_mp: pools.mp,
            stamina: stats.training.stamina.ceil().max(0.) as u32,
            max_stamina,
        }
    });

    let current = Look {
        race: stats.race,
        ..menu.look
    };
    let helmet = current.helmet(stats.gear).map(|h| h.0);
    let same_head = cache
        .head
        .as_ref()
        .is_some_and(|(look, cap, _)| *look == current && *cap == helmet);
    if next == cache.last && (next.is_none() || (!locale.is_changed() && same_head)) {
        return;
    }
    cache.last = next;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let Some(values) = next else { return };

    if !same_head {
        cache.head = Some((
            current,
            helmet,
            images.add(equipped_head(current, stats.gear)),
        ));
    }
    let portrait = cache.head.as_ref().unwrap().2.clone();
    let font = assets.load("ui/menu/Lato-Bold.ttf");

    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                left: px(18),
                top: px(18),
                height: px(88),
                column_gap: px(2),
                ..default()
            },
        ))
        .with_children(|hud| {
            if !values.legacy_terrain {
                hud.spawn(Node {
                    position_type: PositionType::Absolute,
                    top: px(93),
                    left: px(156),
                    column_gap: px(4),
                    ..default()
                })
                .with_children(|row| {
                    need(
                        row,
                        &font,
                        assets.load("ui/hud/satiety.png"),
                        locale.text("hud.satiety"),
                        values.satiety,
                        Color::srgb_u8(255, 169, 81),
                    );
                    need(
                        row,
                        &font,
                        assets.load("ui/hud/hydration.png"),
                        locale.text("hud.water"),
                        values.hydration,
                        Color::srgb_u8(72, 226, 239),
                    );
                });
            }
            hud.spawn((
                Node {
                    width: px(154),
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
                            width: px(86),
                            height: px(86),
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
                                width: px(68),
                                height: px(68),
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
                            crate::theme::GOLD,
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
                    264.,
                    assets.load("ui/hud/heart.png"),
                    values.hp,
                    values.max_hp,
                    Color::srgb_u8(224, 47, 65),
                );
                bar(
                    bars,
                    &font,
                    246.,
                    assets.load("ui/hud/crystal.png"),
                    values.mp,
                    values.max_mp,
                    Color::srgb_u8(24, 151, 231),
                );
                bar(
                    bars,
                    &font,
                    228.,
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
    fn portrait_reflects_equipped_headgear() {
        let look = super::Look::default();
        let mut images = std::collections::HashSet::new();
        images.insert(super::head_image(look).data.unwrap());
        let mut gear = crate::game::Gear::default();
        gear.clothes[0] = true;
        for outer in [
            None,
            Some(crate::game::Layer::Wood),
            Some(crate::game::Layer::Iron),
        ] {
            gear.outer[0] = outer;
            assert!(images.insert(super::equipped_head(look, gear).data.unwrap()));
        }
    }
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
        assert_eq!(super::bar_fraction(0, 100), 0.);
        assert_eq!(super::bar_fraction(50, 100), 0.5);
        assert_eq!(super::bar_fraction(200, 100), 1.);
        assert_eq!(super::bar_fraction(10, 0), 1.);
    }
}
