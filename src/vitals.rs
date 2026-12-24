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

fn blend(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0., 1.);
    let lo = a.to_be_bytes();
    let hi = b.to_be_bytes();
    u32::from_be_bytes(std::array::from_fn(|i| {
        (lo[i] as f32 * (1. - t) + hi[i] as f32 * t).round() as u8
    }))
}

fn medallion(a: f32, b: f32, r: f32, xp: u32) -> u32 {
    let angle = (-a).atan2(-b).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
    let lit = angle < (xp % 100) as f32 / 100.;
    match r {
        r if r > 42. => blend(0x040810ff, 0x354158ff, (-a - b) / 60.),
        r if r > 40. => 0x091121ff,
        r if r > 39. => 0x254972ff,
        r if r > 35. => {
            let gleam = 1. - ((r - 37.) / 2.).abs();
            if lit {
                blend(0x007fffff, 0x5efbffff, gleam)
            } else {
                blend(0x073465ff, 0x028ceaff, gleam * (0.6 + b / 100.))
            }
        }
        r if r > 33. => 0x040912ff,
        r if r > 32. => 0x172b43ff,
        _ => blend(0x050a1299, 0x14233699, (r - b) / 64.),
    }
}

fn pixel(x: f32, y: f32, v: Values) -> u32 {
    let (a, b) = (x - 46., y - 46.);
    let r = a.hypot(b);
    if r < 44. {
        return medallion(a, b, r, v.xp);
    }
    let health = y < 35.;
    let (center, half, end, n, max) = if health {
        (17., 15., 428., v.hp, v.max_hp)
    } else {
        (50., 12., 314., v.mp, v.max_mp)
    };
    let dy = y - center;
    let d = (half - dy.abs())
        .min((end - x - dy.abs() * 0.8) * 0.78)
        .min(r - 46.);
    if x < 46. || d < 0. {
        return 0;
    }
    if d < 2.5 {
        return 0x070b12ff;
    }
    let bright = if health { 0xff3635ff } else { 0x00b8ffff };
    if d < 3.8 {
        return blend(
            bright,
            0xffffffff,
            (1. - (x - (end + 90.) * 0.5).abs() / 90.) * 0.65,
        );
    }
    // The heart and crystal are vector silhouettes, independent of the item atlas.
    let dx = (x - 110.).abs();
    if health && ((dx - 2.95).hypot(dy + 2.) < 3.65 || (dy >= -1. && dx + dy * 0.96 < 6.2)) {
        return 0xfff4f4ff;
    }
    if !health && dx + dy.abs() * 0.76 < 5.4 {
        return if dx + dy.abs() * 0.76 > 4.1 {
            0xe2ffffff
        } else {
            blend(0x19bafaff, 0xafffffff, 0.5 - dy / 12.)
        };
    }
    if (x - 126.).abs() < 0.65 && dy.abs() < 6.8 {
        return 0xffffff9f;
    }
    let fraction = n as f32 / max as f32;
    if fraction < 1. && x > 91. + (end - 91.) * fraction {
        return blend(0x11182888, 0x28334988, 0.5 - dy / half);
    }
    let (base, light) = if health {
        (0x600411ff, 0xef121bff)
    } else {
        (0x031c52ff, 0x008affff)
    };
    let shine = 0.28 - 0.28 * dy / half
        + if dy < 0. { 0.21 } else { 0. }
        + 0.18 * (1. - (x - (end + 90.) * 0.5).abs() / 165.);
    blend(base, light, shine)
}

fn draw(image: &mut Image, v: Values) {
    for (i, p) in image
        .data
        .as_mut()
        .unwrap()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x = (i % (WIDTH * SCALE)) as f32 / SCALE as f32;
        let y = (i / (WIDTH * SCALE)) as f32 / SCALE as f32;
        p.copy_from_slice(&pixel(x, y, v).to_be_bytes());
    }
}

#[derive(Default)]
pub struct DisplayCache {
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
    draw(images.get_mut(&*handle).unwrap(), v);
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
    let lit = pixel(20., 20., v);
    let unlit = pixel(46., 82., v);
    assert_ne!(lit, pixel(72., 20., v));
    v.xp = 60;
    assert_ne!(unlit, pixel(46., 82., v));
    v.xp = 100;
    assert_ne!(pixel(20., 20., v), lit);
    assert_eq!(pixel(46., 82., v), unlit);
    let empty = pixel(365., 17., v);
    let mana = pixel(279., 50., v);
    assert_eq!(empty & 255, 136);
    assert_eq!(mana & 255, 136);
    assert_eq!(pixel(46., 46., v) & 255, 153);
    assert_ne!(pixel(180., 2., v), 0);
    assert_eq!(pixel(180., 1., v), 0);
    v.hp = 20;
    v.mp = 10;
    assert_ne!(pixel(365., 17., v), empty);
    assert_ne!(pixel(279., 50., v), mana);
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
