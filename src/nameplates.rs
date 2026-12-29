//! Project health above visible actors using the main camera (never the hand camera).
use crate::{game::Session, player::Player, world::World};
use bevy::{prelude::*, window::CursorOptions};
#[derive(Component)]
pub struct HealthLabel {
    pub current: u32,
    pub max: u32,
    pub height: f32,
    pub name: String,
}
#[derive(Component)]
pub struct Plate;
#[derive(Component)]
pub struct Fill;
#[derive(Component)]
pub struct Label;
#[derive(Default)]
pub struct Plates(Vec<PlateState>);
struct PlateState {
    parent: Entity,
    text: Entity,
    bar: Entity,
    point: Vec2,
    hp: u32,
    max: u32,
    name: String,
}
#[allow(clippy::too_many_arguments)]
pub fn update(
    mut commands: Commands,
    session: Res<Session>,
    menu: Res<crate::menu::Menu>,
    world: Res<World>,
    locale: Res<crate::i18n::Locale>,
    assets: Res<AssetServer>,
    cursor: Single<&CursorOptions>,
    camera: Query<(&Camera, &GlobalTransform), With<Player>>,
    others: Query<(&GlobalTransform, &HealthLabel), Without<Player>>,
    mut pool: Local<Plates>,
) {
    let mut used = 0;
    if !menu.hide_hud
        && !session.menu
        && !cursor.visible
        && let Ok((cam, tf)) = camera.single()
    {
        let eye = tf.translation();
        let mut show = |pos: Vec3, name: &str, hp: u32, max: u32, height: f32| {
            let mut delta = pos - eye;
            world.settings.cross(&mut delta);
            if hp == 0
                || max == 0
                || delta.length_squared() > 32. * 32.
                || !crate::life::clear(&world, eye, delta)
            {
                return;
            }
            let Ok(pt) = cam.world_to_viewport(tf, eye + delta + Vec3::Y * height) else {
                return;
            };
            if !cam.logical_viewport_rect().is_some_and(|r| r.contains(pt)) {
                return;
            }
            let root = Node {
                position_type: PositionType::Absolute,
                left: px(pt.x - 72.),
                top: px(pt.y - 39.),
                width: px(144),
                height: px(35),
                padding: UiRect::axes(px(6), px(3)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            };
            let caption = || Text::new(format!("{name}   {hp} / {max}"));
            let fill = Node {
                width: percent(100. * hp as f32 / max as f32),
                height: percent(100),
                ..default()
            };
            if let Some(old) = pool.0.get_mut(used) {
                if old.point != pt {
                    commands.entity(old.parent).insert(root);
                    old.point = pt;
                }
                if old.hp != hp || old.max != max || old.name != name {
                    commands.entity(old.text).insert(caption());
                    commands.entity(old.bar).insert(fill);
                    old.hp = hp;
                    old.max = max;
                    name.clone_into(&mut old.name);
                }
            } else {
                let radius = BorderRadius::all(px(6));
                let text = commands
                    .spawn((
                        Label,
                        caption(),
                        TextFont {
                            font: assets.load("ui/menu/Lato-Bold.ttf"),
                            font_size: 14.,
                            ..default()
                        },
                        TextColor(Color::srgb_u8(255, 235, 195)),
                    ))
                    .id();
                let bar = commands
                    .spawn((
                        Fill,
                        fill,
                        radius,
                        BackgroundColor(Color::srgb_u8(234, 49, 76)),
                    ))
                    .id();
                let track = commands
                    .spawn((
                        Node {
                            width: percent(100),
                            height: px(7),
                            ..default()
                        },
                        radius,
                        BackgroundColor(Color::srgb_u8(73, 35, 49)),
                    ))
                    .add_child(bar)
                    .id();
                let parent = commands
                    .spawn((
                        Plate,
                        root,
                        BackgroundColor(Color::srgba(0.025, 0.035, 0.065, 0.94)),
                        BorderRadius::all(px(10)),
                    ))
                    .add_children(&[text, track])
                    .id();
                pool.0.push(PlateState {
                    parent,
                    text,
                    bar,
                    point: pt,
                    hp,
                    max,
                    name: name.to_owned(),
                });
            }
            used += 1;
        };
        let e = &session.encounter;
        show(
            e.pos,
            locale.text("mob.wisp"),
            e.hp.into(),
            crate::life::WISP_HP.into(),
            0.62,
        );
        for (tr, h) in &others {
            show(tr.translation(), &h.name, h.current, h.max, h.height);
        }
    }
    for old in pool.0.drain(used..) {
        commands.entity(old.parent).despawn();
    }
}
