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
            empty: load("hud/empty.png"),
            full: load("hud/full.png"),
        }
    }
}

// The two panels share a layout. Only the reveal boundaries depend on gameplay.
fn filled(x: f32, y: f32, v: Values) -> bool {
    if x < 91. {
        let angle = (46. - x).atan2(46. - y).rem_euclid(std::f32::consts::TAU);
        return angle / std::f32::consts::TAU < (v.xp % 100) as f32 / 100.;
    }
    let (end, n, max) = if y < 35. {
        (428., v.hp, v.max_hp)
    } else {
        (314., v.mp, v.max_mp)
    };
    x <= 91. + (end - 91.) * (n as f32 / max.max(1) as f32)
}

fn draw(image: &mut Image, v: Values, skin: &Skin) {
    let pixels = image.data.as_mut().unwrap().as_chunks_mut::<4>().0;
    for (i, p) in pixels.iter_mut().enumerate() {
        let offset = i * 4;
        let empty = &skin.empty[offset..offset + 4];
        let full = &skin.full[offset..offset + 4];
        let x = (i % (WIDTH * SCALE)) as f32 / SCALE as f32;
        let y = (i / (WIDTH * SCALE)) as f32 / SCALE as f32;
        p.copy_from_slice(if empty == full || filled(x, y, v) {
            full
        } else {
            empty
        });
    }
}

#[derive(Default)]
pub struct DisplayCache {
    skin: Skin,
    last: Option<Values>,
    image: Option<Handle<Image>>,
}
pub fn update(
    ui: (Res<crate::i18n::Locale>, Res<AssetServer>),
    mut commands: Commands,
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<Panel>>,
    mut cache: Local<DisplayCache>,
) {
    let (locale, assets) = ui;
    let s = &session.stats;
    let next = (!session.menu && !cursor.visible && !s.creative).then_some(Values {
        hp: s.hp,
        mp: s.mana.0.floor() as u32,
        max_hp: s.pools().hp,
        max_mp: s.pools().mp,
        xp: s.xp,
    });
    if next == cache.last && !locale.is_changed() {
        return;
    }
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
    draw(images.get_mut(&*handle).unwrap(), v, &cache.skin);
    let font = assets.load("menu/Lato-Bold.ttf");
    commands
        .spawn((
            Panel,
            ImageNode::new(handle.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                top: px(12),
                width: px(WIDTH as f32),
                height: px(HEIGHT as f32),
                ..default()
            },
        ))
        .with_children(|p| {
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
    let mut v = Values {
        hp: 10,
        mp: 5,
        max_hp: 20,
        max_mp: 10,
        xp: 25,
    };
    assert!(filled(20., 20., v));
    assert!(!filled(72., 20., v));
    assert!(!filled(46., 82., v));
    v.xp = 60;
    assert!(filled(46., 82., v));
    v.xp = 100;
    assert!(!filled(20., 20., v));
    assert!(!filled(46., 82., v));
    assert!(!filled(365., 17., v));
    assert!(!filled(279., 50., v));
    v.hp = 20;
    assert!(filled(365., 17., v));
    assert!(!filled(279., 50., v));
    v.mp = 10;
    assert!(filled(279., 50., v));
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

pub fn stamina(
    mut commands: Commands,
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    track: Query<Entity, With<StaminaTrack>>,
    mut fill: Query<&mut Node, With<StaminaFill>>,
) {
    let s = &session.stats;
    let fraction = s.training.stamina / s.max_stamina();
    if session.menu || cursor.visible || s.creative || fraction >= 1. {
        for id in &track {
            commands.entity(id).despawn();
        }
        return;
    }
    let width = percent(100. * fraction);
    if let Ok(mut bar) = fill.single_mut() {
        bar.width = width;
        return;
    }
    commands
        .spawn((
            StaminaTrack,
            Node {
                position_type: PositionType::Absolute,
                left: px(110),
                top: px(110),
                width: px(230),
                height: px(9),
                padding: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(9, 24, 35)),
            BorderRadius::all(px(5)),
        ))
        .with_child((
            StaminaFill,
            Node {
                width,
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(100, 233, 165)),
            BorderRadius::all(px(4)),
        ));
}
