//! Unified character, level and survival HUD.
use crate::{avatar::Look, game::Session, menu::Menu};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const HEAD_SIZE: usize = 48;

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
    [
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
        255,
    ]
}

fn rect(data: &mut [u8], x: usize, y: usize, w: usize, h: usize, rgba: [u8; 4]) {
    for py in y..(y + h).min(HEAD_SIZE) {
        for px in x..(x + w).min(HEAD_SIZE) {
            let i = (py * HEAD_SIZE + px) * 4;
            data[i..i + 4].copy_from_slice(&rgba);
        }
    }
}

/// A crisp, small head portrait using the active character appearance palette.
fn head_image(look: Look) -> Image {
    let palettes = look.palettes();
    let skin = color(palettes[0].1[look.colors[0].min(5)]);
    let hair = color(palettes[1].1[look.colors[1].min(5)]);
    let eyes = color(palettes[2].1[look.colors[2].min(5)]);
    let shade = |c: [u8; 4], k: f32| {
        [
            (c[0] as f32 * k) as u8,
            (c[1] as f32 * k) as u8,
            (c[2] as f32 * k) as u8,
            255,
        ]
    };
    let outline = [25, 30, 43, 255];
    let white = [238, 241, 238, 255];
    let mut data = vec![0; HEAD_SIZE * HEAD_SIZE * 4];

    // Hair silhouette and face: intentionally blocky to match the voxel avatar art.
    rect(&mut data, 8, 5, 32, 34, outline);
    rect(&mut data, 10, 4, 28, 12, hair);
    rect(&mut data, 7, 11, 6, 25, hair);
    rect(&mut data, 35, 11, 6, 25, hair);
    rect(&mut data, 12, 12, 24, 27, skin);
    rect(&mut data, 12, 12, 24, 3, shade(skin, 0.88));
    rect(&mut data, 12, 34, 24, 5, shade(skin, 0.78));

    // Fringe, side locks and a few highlights.
    rect(&mut data, 10, 8, 28, 7, hair);
    rect(&mut data, 10, 13, 7, 6, hair);
    rect(&mut data, 31, 12, 7, 5, hair);
    rect(&mut data, 13, 6, 8, 3, shade(hair, 1.18));
    rect(&mut data, 25, 5, 8, 3, shade(hair, 1.10));
    rect(&mut data, 8, 21, 4, 11, shade(hair, 0.78));
    rect(&mut data, 36, 20, 4, 12, shade(hair, 0.78));

    // Pixel eyes, eye highlights, nose and mouth.
    rect(&mut data, 15, 21, 7, 5, white);
    rect(&mut data, 27, 21, 7, 5, white);
    rect(&mut data, 17, 21, 4, 5, eyes);
    rect(&mut data, 29, 21, 4, 5, eyes);
    rect(&mut data, 18, 21, 2, 2, [255, 255, 255, 255]);
    rect(&mut data, 30, 21, 2, 2, [255, 255, 255, 255]);
    rect(&mut data, 23, 26, 3, 4, shade(skin, 0.76));
    rect(&mut data, 20, 33, 9, 2, [111, 54, 59, 255]);

    // Elven ears remain visible outside the hair silhouette.
    if matches!(
        look.race,
        crate::avatar::Race::Elf
            | crate::avatar::Race::Dusk
            | crate::avatar::Race::HalfElf
            | crate::avatar::Race::HalfDusk
    ) {
        rect(&mut data, 3, 19, 8, 7, skin);
        rect(&mut data, 37, 19, 8, 7, skin);
        rect(&mut data, 3, 19, 3, 2, shade(skin, 1.12));
        rect(&mut data, 42, 19, 3, 2, shade(skin, 1.12));
    }

    // A compact beard hint for male dwarves.
    if look.race == crate::avatar::Race::Dwarf && look.sex == crate::avatar::Sex::Male {
        rect(&mut data, 14, 31, 20, 8, hair);
        rect(&mut data, 18, 38, 12, 3, shade(hair, 0.82));
    }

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

fn bar(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    symbol: &str,
    value: u32,
    max: u32,
    fill: Color,
    symbol_color: Color,
) {
    parent.spawn(Node {
        width: px(326),
        height: px(23),
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: px(7),
        ..default()
    })
    .with_children(|row| {
        row.spawn(Node {
            width: px(23),
            height: px(23),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|icon| text(icon, font, symbol, 22., symbol_color));

        let fraction = (value as f32 / max.max(1) as f32).clamp(0., 1.);
        row.spawn((
            Node {
                position_type: PositionType::Relative,
                flex_grow: 1.,
                height: px(22),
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
            track.spawn(Node {
                position_type: PositionType::Absolute,
                right: px(8),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|value_label| {
                text(value_label, font, format!("{value} / {max}"), 14., Color::WHITE);
            });
        });
    });
}

pub fn update(
    mut commands: Commands,
    session: Res<Session>,
    menu: Res<Menu>,
    cursor: Single<&CursorOptions>,
    locale: Res<crate::i18n::Locale>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<Panel>>,
    mut cache: Local<DisplayCache>,
) {
    let stats = &session.stats;
    let next = (!session.menu && !cursor.visible && !stats.creative).then(|| {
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
        && !locale.is_changed()
        && cache.head.as_ref().is_some_and(|(look, _)| *look == menu.look)
    {
        return;
    }
    cache.last = next;
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    let Some(values) = next else { return };

    if cache.head.as_ref().is_none_or(|(look, _)| *look != menu.look) {
        cache.head = Some((menu.look, images.add(head_image(menu.look))));
    }
    let portrait = cache.head.as_ref().unwrap().1.clone();
    let font = assets.load("ui/menu/Lato-Bold.ttf");

    commands.spawn((
        Panel,
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            top: px(18),
            width: px(520),
            height: px(108),
            padding: UiRect::all(px(8)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(8),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.018, 0.038, 0.075, 0.84)),
        BorderColor::all(Color::srgba(0.24, 0.36, 0.51, 0.94)),
        BorderRadius::all(px(20)),
    ))
    .with_children(|panel| {
        panel.spawn((
            Node {
                width: px(84),
                height: px(84),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(3)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.045, 0.075, 0.98)),
            BorderColor::all(Color::srgba(0.40, 0.58, 0.76, 0.98)),
            BorderRadius::all(percent(50)),
        ))
        .with_children(|frame| {
            frame.spawn((
                ImageNode::new(portrait),
                Node { width: px(66), height: px(66), ..default() },
                BorderRadius::all(percent(50)),
            ));
        });

        panel.spawn(Node {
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
                13.,
                Color::srgb_u8(191, 210, 231),
            );
            text(
                level,
                &font,
                values.level.to_string(),
                34.,
                Color::WHITE,
            );
        });

        panel.spawn(Node {
            width: px(326),
            height: px(82),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|bars| {
            bar(
                bars,
                &font,
                "♥",
                values.hp,
                values.max_hp,
                Color::srgb_u8(224, 47, 65),
                Color::srgb_u8(255, 72, 83),
            );
            bar(
                bars,
                &font,
                "◆",
                values.mp,
                values.max_mp,
                Color::srgb_u8(24, 151, 231),
                Color::srgb_u8(75, 196, 255),
            );
            bar(
                bars,
                &font,
                "ϟ",
                values.stamina,
                values.max_stamina,
                Color::srgb_u8(239, 184, 43),
                Color::srgb_u8(255, 207, 63),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bar_fraction_is_bounded_and_handles_empty_pools() {
        let fraction = |value: u32, max: u32| (value as f32 / max.max(1) as f32).clamp(0., 1.);
        assert_eq!(fraction(0, 100), 0.);
        assert_eq!(fraction(50, 100), 0.5);
        assert_eq!(fraction(200, 100), 1.);
        assert_eq!(fraction(10, 0), 1.);
    }
}
