//! The survival HUD has one small, reusable texture. Redraw it only when a displayed value changes.
use crate::game::Session;
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const WIDTH: usize = 430;
const HEIGHT: usize = 92;
const SCALE: usize = 2;
#[derive(Component)]
pub struct Panel;
#[derive(Clone, Copy, PartialEq)]
pub struct Values {
    hp: u32,
    mp: u32,
    max_hp: u32,
    max_mp: u32,
    xp: u32,
}

struct Skin {
    empty: Vec<u8>,
    full: Vec<u8>,
}

impl Default for Skin {
    fn default() -> Self {
        let load = |name: &str| {
            let path = crate::paths::assets().join(name);
            let w = (WIDTH * SCALE) as u32;
            let h = (HEIGHT * SCALE) as u32;
            crate::paths::read_limited(&path, 4 * 1024 * 1024)
                .ok()
                .and_then(|bytes| crate::textures::png(&bytes, w, h).ok())
                .filter(|img| img.width() == w && img.height() == h)
                .map(|img| img.into_rgba8().into_raw())
                .unwrap_or_else(|| {
                    warn!("{}: wymagany PNG {w} × {h}", path.display());
                    vec![0; WIDTH * HEIGHT * SCALE * SCALE * 4]
                })
        };
        Self {
            empty: load("ui/hud/empty.png"),
            full: load("ui/hud/full.png"),
        }
    }
}

// The two panels share a layout. Only the reveal boundaries depend on gameplay.
fn xp_filled(x: f32, y: f32, xp: u32) -> bool {
    let angle = (46. - x).atan2(46. - y).rem_euclid(std::f32::consts::TAU);
    angle / std::f32::consts::TAU < (xp % 100) as f32 / 100.
}

const BAR_START: usize = 91 * SCALE;
const ROW: usize = WIDTH * SCALE * 4;

fn draw(data: &mut [u8], v: Values, last: Option<Values>, skin: &Skin) {
    // Keep the previous frame in place. A mana tick need not touch the XP ring.
    if last.is_none_or(|old| old.xp % 100 != v.xp % 100) {
        for y in 0..HEIGHT * SCALE {
            for x in 0..BAR_START {
                let i = y * ROW + x * 4;
                let empty = &skin.empty[i..i + 4];
                let full = &skin.full[i..i + 4];
                let lit = empty != full
                    && xp_filled(x as f32 / SCALE as f32, y as f32 / SCALE as f32, v.xp);
                data[i..i + 4].copy_from_slice(if lit { full } else { empty });
            }
        }
    }
    for (rows, end, value, max, old) in [
        (
            0..35 * SCALE,
            428.,
            v.hp,
            v.max_hp,
            last.map(|p| (p.hp, p.max_hp)),
        ),
        (
            35 * SCALE..HEIGHT * SCALE,
            314.,
            v.mp,
            v.max_mp,
            last.map(|p| (p.mp, p.max_mp)),
        ),
    ] {
        if old == Some((value, max)) {
            continue;
        }
        // Include the boundary pixel, as in the original x <= limit test.
        let limit = 91. + (end - 91.) * (value as f32 / max.max(1) as f32);
        let split = (limit.min(WIDTH as f32) * SCALE as f32) as usize + 1;
        for y in rows {
            let start = y * ROW + BAR_START * 4;
            let mid = y * ROW + split.min(WIDTH * SCALE) * 4;
            let stop = (y + 1) * ROW;
            data[start..mid].copy_from_slice(&skin.full[start..mid]);
            data[mid..stop].copy_from_slice(&skin.empty[mid..stop]);
        }
    }
}

#[derive(Default)]
pub struct DisplayCache {
    skin: Option<Skin>,
    last: Option<Values>,
    image: Option<Handle<Image>>,
}
pub fn update(
    ui: (Res<crate::i18n::Locale>, Res<AssetServer>),
    mut commands: Commands,
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    stage: Res<crate::hand::Stage>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<Panel>>,
    mut cache: Local<DisplayCache>,
) {
    let (locale, assets) = ui;
    let s = &session.stats;
    let next = (!session.menu && !cursor.visible && !s.creative).then(|| {
        let pools = s.pools();
        Values {
            hp: s.hp,
            mp: s.mana.0.floor() as u32,
            max_hp: pools.hp,
            max_mp: pools.mp,
            xp: s.xp,
        }
    });
    if next == cache.last && !locale.is_changed() {
        return;
    }
    let last = cache.last;
    cache.last = next;
    for id in &roots {
        commands.entity(id).despawn();
    }
    let Some(v) = next else { return };
    let cache = &mut *cache;
    let handle = cache.image.get_or_insert_with(|| {
        images.add(Image::new_fill(
            Extent3d {
                width: (WIDTH * SCALE) as u32,
                height: (HEIGHT * SCALE) as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0; 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ))
    });
    if last != next {
        let image = images.get_mut(&*handle).unwrap();
        draw(
            image.data.as_mut().unwrap(),
            v,
            last,
            cache.skin.get_or_insert_with(Skin::default),
        );
    }
    let font = assets.load("ui/menu/Lato-Bold.ttf");
    commands
        .spawn((
            Panel,
            ImageNode::new(handle.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: px(88),
                top: px(12),
                width: px(WIDTH as f32),
                height: px(HEIGHT as f32),
                ..default()
            },
        ))
        .with_children(|p| {
            // Live character portrait, rendered by the existing lightweight portrait camera.
            p.spawn((
                ImageNode::new(stage.image.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-76),
                    top: px(5),
                    width: px(64),
                    height: px(80),
                    border: UiRect::all(px(2)),
                    ..default()
                },
                BorderRadius::all(px(32)),
                BorderColor::all(Color::srgba(0.55, 0.72, 0.91, 0.95)),
                BackgroundColor(Color::srgba(0.02, 0.04, 0.08, 0.9)),
            ));
            let silver = Color::srgb_u8(201, 218, 237);
            let mut label = |x: f32, y: f32, w: f32, size: f32, color: Color, value: String| {
                p.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(y - 10.),
                    height: px(20),
                    width: px(w),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_child((
                    Text::new(value),
                    TextColor(color),
                    TextFont {
                        font: font.clone(),
                        font_size: size,
                        ..default()
                    },
                    TextShadow {
                        offset: Vec2::new(1., 1.),
                        color: Color::BLACK,
                    },
                ));
            };
            label(16., 33., 60., 12., silver, locale.text("hud.level").into());
            label(
                16.,
                54.,
                60.,
                if s.level() < 1000 { 30. } else { 11. },
                Color::WHITE,
                s.level().to_string(),
            );
            for (y, key, n, max, end) in [
                (17., locale.text("hud.hp"), v.hp, v.max_hp, 407.),
                (50., locale.text("hud.mp"), v.mp, v.max_mp, 297.),
            ] {
                label(132., y, 30., 15., Color::WHITE, key.into());
                let size = if max >= 1000 {
                    13.
                } else if y < 40. {
                    17.
                } else {
                    15.
                };
                let width = if max >= 1000 { 90. } else { 76. };
                label(
                    end - width,
                    y,
                    width,
                    size,
                    Color::WHITE,
                    format!("{n} / {max}"),
                );
            }
        });
}

#[test]
fn xp_starts_at_noon_and_wraps_after_level_up() {
    assert!(xp_filled(20., 20., 25));
    assert!(!xp_filled(72., 20., 25));
    assert!(!xp_filled(46., 82., 25));
    assert!(xp_filled(46., 82., 60));
    assert!(!xp_filled(20., 20., 100));
}

#[test]
fn incremental_hud_matches_per_pixel_rendering() {
    let skin = Skin::default();
    let mut data = vec![0; skin.empty.len()];
    let mut last = None;
    let mut v = Values {
        hp: 10,
        mp: 5,
        max_hp: 20,
        max_mp: 10,
        xp: 25,
    };
    for (hp, mp, xp, max_hp) in [
        (10, 5, 25, 20),
        (10, 9, 25, 20),
        (10, 9, 25, 30),
        (10, 9, 100, 30),
        (0, 0, 0, 20),
        (20, 10, 99, 20),
    ] {
        v = Values {
            hp,
            mp,
            xp,
            max_hp,
            ..v
        };
        draw(&mut data, v, last, &skin);
        last = Some(v);
        for i in (0..data.len()).step_by(4) {
            let x = (i % ROW / 4) as f32 / SCALE as f32;
            let y = (i / ROW) as f32 / SCALE as f32;
            let lit = if x < 91. {
                xp_filled(x, y, xp)
            } else if y < 35. {
                x <= 91. + 337. * (hp as f32 / max_hp as f32)
            } else {
                x <= 91. + 223. * (mp as f32 / v.max_mp as f32)
            };
            let expected = if lit { &skin.full } else { &skin.empty };
            assert_eq!(data[i..i + 4], expected[i..i + 4]);
        }
    }
}

#[test]
fn hud_panels_have_visible_progress_in_all_three_regions() {
    let skin = Skin::default();
    for (x, y) in [(20, 20), (365, 17), (279, 50)] {
        let i = (y * WIDTH * SCALE + x) * SCALE * 4;
        assert_ne!(skin.empty[i..i + 4], skin.full[i..i + 4]);
        assert_ne!(skin.full[i + 3], 0);
    }
}

#[derive(Component)]
pub struct StaminaTrack;
#[derive(Component)]
pub struct StaminaFill;

#[derive(Component)]
pub struct EnergyValue;

pub fn stamina(
    mut commands: Commands,
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    assets: Res<AssetServer>,
    track: Query<Entity, With<StaminaTrack>>,
    mut fill: Query<(&mut Node, &mut ImageNode), With<StaminaFill>>,
    mut label: Query<&mut Text, With<EnergyValue>>,
) {
    let s = &session.stats;
    if session.menu || cursor.visible || s.creative {
        for id in &track {
            commands.entity(id).despawn();
        }
        return;
    }
    let exhausted = s.training.exhaustion > 0.;
    let fraction = if exhausted {
        1.
    } else {
        s.training.stamina / s.max_stamina()
    };
    let width = (492. * fraction).round();
    let max = s.max_stamina();
    let value = format!("{} / {}", (s.training.stamina.ceil()).min(max), max);
    let texture = if exhausted {
        "ui/hud/depleted.png"
    } else {
        "ui/hud/energy.png"
    };
    let rect = Rect::new(0., 0., width, 52.);
    if let Ok((mut node, mut image)) = fill.single_mut() {
        if node.width != px(width / 2.) {
            node.width = px(width / 2.);
            image.rect = Some(rect);
        }
        let handle = assets.load(texture);
        if image.image != handle {
            image.image = handle;
        }
        if let Ok(mut text) = label.single_mut()
            && text.0 != value
        {
            text.0 = value;
        }
        return;
    }
    commands
        .spawn((
            StaminaTrack,
            ImageNode::new(assets.load("ui/hud/reserve.png")),
            Node {
                position_type: PositionType::Absolute,
                left: px(88),
                top: px(104),
                width: px(246),
                height: px(26),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                StaminaFill,
                ImageNode {
                    rect: Some(rect),
                    ..ImageNode::new(assets.load(texture))
                },
                Node {
                    position_type: PositionType::Absolute,
                    width: px(width / 2.),
                    height: px(26),
                    ..default()
                },
            ));
            for (x, w, text) in [(62., 30., "EN".to_owned()), (151., 76., value)] {
                p.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    width: px(w),
                    height: px(26),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|c| {
                    let mut t = c.spawn((
                        Text::new(text),
                        TextFont {
                            font: assets.load("ui/menu/Lato-Bold.ttf"),
                            font_size: 15.,
                            ..default()
                        },
                        TextShadow {
                            offset: Vec2::ONE,
                            color: Color::BLACK,
                        },
                    ));
                    if x > 100. {
                        t.insert(EnergyValue);
                    }
                });
            }
        });
}
