//! Independent UI markers. Moving a pin never rebuilds the terrain image.
use super::{Menu, Page, Player, SIZE, Session, World};
use crate::game::navigation::{Navigation, offset};
use bevy::{prelude::*, ui::RelativeCursorPosition};

#[derive(Component)]
pub struct Board;
#[derive(Component, Clone, Copy)]
pub struct Pin {
    index: usize,
    big: bool,
}
#[derive(Component)]
pub struct Legend(usize);
#[derive(Component)]
pub struct Instructions;

pub fn icons(images: &mut Assets<Image>) -> [Handle<Image>; 2] {
    // Two-tone silhouettes with a dark outline: flag and skull.
    [
        (
            [
                " xxxxxxx ",
                " xxxxxxxx",
                " xxxxxxx ",
                " xxxxxx  ",
                " xxxxx   ",
                " x       ",
                " x       ",
                " x       ",
                " x       ",
            ],
            [78, 244, 251],
        ),
        (
            [
                "  xxxxx  ",
                " xxxxxxx ",
                "xxxxxxxxx",
                "x  xxx  x",
                "x  xxx  x",
                " xxx xxx ",
                "  xxxxx  ",
                "  x x x  ",
                "         ",
            ],
            [255, 109, 91],
        ),
    ]
    .map(|(shape, rgb)| {
        let mut data = vec![0; 13 * 13 * 4];
        for pass in [2i32, 0] {
            for (row, line) in shape.iter().enumerate() {
                for (col, value) in line.bytes().enumerate() {
                    if value != b'x' {
                        continue;
                    }
                    for z in -pass..=pass {
                        for x in -pass..=pass {
                            if x * x + z * z > 5 {
                                continue;
                            }
                            let at = (col as i32 + 2 + x + 13 * (row as i32 + 2 + z)) as usize * 4;
                            let [r, g, b] = if pass > 0 { [8, 24, 45] } else { rgb };
                            data[at..at + 4].copy_from_slice(&[r, g, b, 255]);
                        }
                    }
                }
            }
        }
        let mut image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: 13,
                height: 13,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            data,
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = bevy::image::ImageSampler::nearest();
        images.add(image)
    })
}

pub fn pins(parent: &mut ChildSpawnerCommands, big: bool, icons: &[Handle<Image>; 2]) {
    let size = if big { 26. } else { 15. };
    for (index, image) in icons.iter().enumerate() {
        parent.spawn((
            Pin { index, big },
            ImageNode::new(image.clone()),
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                width: px(size),
                height: px(size),
                margin: UiRect::axes(px(-0.5 * size), px(-0.5 * size)),
                ..default()
            },
        ));
    }
}

pub fn legend(parent: &mut ChildSpawnerCommands, icons: &[Handle<Image>; 2], font: &TextFont) {
    parent
        .spawn(Node {
            column_gap: px(22),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            for (i, image) in icons.iter().enumerate() {
                row.spawn(Node {
                    column_gap: px(6),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|cell| {
                    cell.spawn((ImageNode::new(image.clone()), crate::hud::square(21.)));
                    cell.spawn((
                        Legend(i),
                        Text::default(),
                        font.clone(),
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });
    parent.spawn((
        Instructions,
        Text::default(),
        font.clone(),
        TextColor(crate::theme::GOLD),
    ));
}

/// Blocks per texel. The minimap stays at 1:1, independently of zoom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Zoom(i32);

impl Default for Zoom {
    fn default() -> Self {
        Self(4)
    }
}

impl Zoom {
    pub fn scale(self, big: bool) -> i32 {
        if big { self.0 } else { 1 }
    }
    fn scroll(&mut self, step: i32) {
        self.0 = match step.cmp(&0) {
            std::cmp::Ordering::Greater => (self.0 / 2).max(1),
            std::cmp::Ordering::Less => (self.0 * 2).min(16),
            std::cmp::Ordering::Equal => self.0,
        };
    }
}

fn pointed(
    scale: i32,
    settings: crate::world::Settings,
    center: IVec2,
    cursor: Vec2,
) -> Option<IVec2> {
    if !cursor.is_finite() || cursor.min_element() < -0.5 || cursor.max_element() >= 0.5 {
        return None;
    }
    let p = center + (cursor * (SIZE * scale as usize) as f32).floor().as_ivec2();
    settings
        .canonical(IVec3::new(p.x, 0, p.y))
        .map(|pos| pos.xz())
}

pub fn select(
    mut menu: ResMut<Menu>,
    wheel: Res<bevy::input::mouse::AccumulatedMouseScroll>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    board: Single<&RelativeCursorPosition, With<Board>>,
) {
    if session.menu || menu.page != Page::Map {
        return;
    }
    if wheel.delta.y.abs() > 0.01 {
        menu.map_zoom.scroll(wheel.delta.y.signum() as i32);
    }
    let previous = session.navigation.flag;
    if mouse.just_pressed(MouseButton::Right) {
        session.navigation.flag = None;
    } else if mouse.just_pressed(MouseButton::Left)
        && board.cursor_over()
        && let Some(cursor) = board.normalized
        && let Some(p) = pointed(
            menu.map_zoom.scale(true),
            world.settings,
            camera.translation.floor().as_ivec3().xz(),
            cursor,
        )
    {
        session.navigation.flag = Some(p.to_array());
    }
    if session.remote && previous != session.navigation.flag {
        menu.requests
            .push(crate::game::inventory::Order::Flag(session.navigation.flag));
    }
}

fn targets(nav: Navigation) -> [Option<IVec2>; 2] {
    [
        nav.flag.map(IVec2::from_array),
        nav.grave.map(|[x, _, z]| IVec2::new(x, z)),
    ]
}

// Keep distant pins just inside the circle or the square, along the true bearing.
fn map_position(delta: IVec2, big: bool, scale: i32) -> Vec2 {
    let blocks = (SIZE * scale as usize) as f32;
    let d = delta.as_vec2() / blocks;
    let ratio = if big {
        d.abs().max_element() / 0.46
    } else {
        d.length() / 0.42
    };
    (Vec2::splat(0.5) + d / ratio.max(1.)) * 100.
}

#[derive(PartialEq)]
pub struct RouteView {
    center: IVec2,
    nav: Navigation,
    big: bool,
    scale: i32,
    hover: Option<IVec2>,
}

#[allow(clippy::too_many_arguments)]
pub fn display(
    menu: Res<Menu>,
    session: Res<Session>,
    world: Res<World>,
    camera: Single<&Transform, With<Player>>,
    board: Single<&RelativeCursorPosition, With<Board>>,
    mut pins: Query<(&Pin, &mut Node)>,
    mut labels: Query<(&Legend, &mut Text), Without<Instructions>>,
    mut guide: Single<&mut Text, With<Instructions>>,
    locale: Res<crate::i18n::Locale>,
    mut previous: Local<Option<RouteView>>,
) {
    if session.menu {
        *previous = None;
        return;
    }
    let big = menu.page == Page::Map;
    let scale = menu.map_zoom.scale(big);
    let center = camera.translation.floor().as_ivec3().xz();
    let hover = if big && board.cursor_over() {
        board
            .normalized
            .and_then(|cursor| pointed(scale, world.settings, center, cursor))
    } else {
        None
    };
    let nav = session.navigation;
    let state = RouteView {
        center,
        nav,
        big,
        scale,
        hover,
    };
    if previous.as_ref() == Some(&state) && !locale.is_changed() {
        return;
    }
    *previous = Some(state);
    let deltas = targets(nav).map(|p| p.map(|p| offset(world.settings, center, p)));
    for (pin, mut node) in &mut pins {
        if pin.big != big {
            continue;
        }
        if let Some(delta) = deltas[pin.index] {
            let at = map_position(delta, big, scale);
            node.display = Display::Flex;
            node.left = percent(at.x);
            node.top = percent(at.y);
        } else {
            node.display = Display::None;
        }
    }
    if !big {
        return;
    }
    let names = ["map.goal", "map.death"];
    let heights = [None, nav.grave.map(|p| p[1])];
    for (label, mut text) in &mut labels {
        let i = label.0;
        let name = locale.text(names[i]);
        let value = match deltas[i] {
            Some(d) => {
                let distance = d.as_vec2().length().round() as u32;
                let level = heights[i]
                    .map(|y| format!("  ·  Y {y}"))
                    .unwrap_or_default();
                format!("{name}  {distance} m{level}")
            }
            None => format!("{name}  —"),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    let title = locale.text("map.pin_help");
    guide.0 = if let Some(p) = hover {
        format!("{title}    ·    X {}  Z {}", p.x, p.y)
    } else {
        title.into()
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_uses_centered_ui_coordinates_and_checks_boundaries() {
        let mut settings = crate::world::Settings {
            radius: 32,
            wrap: false,
        };
        let center = IVec2::new(31, -32);
        assert_eq!(pointed(2, settings, center, Vec2::ZERO), Some(center));
        assert_eq!(pointed(2, settings, center, Vec2::new(0.05, 0.)), None);
        settings.wrap = true;
        assert_eq!(
            pointed(2, settings, center, Vec2::new(0.05, 0.)),
            Some(IVec2::new(-17, -32))
        );
        assert_eq!(pointed(2, settings, center, Vec2::splat(0.5)), None);
        assert_eq!(pointed(2, settings, center, Vec2::NAN), None);
    }

    #[test]
    fn only_the_open_map_accepts_a_click_and_the_pin_crosses_the_seam() {
        let mut app = App::new();
        app.insert_resource(World::generate(
            9,
            crate::world::Settings {
                radius: 32,
                wrap: true,
            },
        ))
        .init_resource::<Session>()
        .init_resource::<Menu>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<bevy::input::mouse::AccumulatedMouseScroll>()
        .add_systems(Update, select);
        app.world_mut()
            .spawn((Player::default(), Transform::from_xyz(31.5, 6., -31.5)));
        let board = app
            .world_mut()
            .spawn((
                Board,
                RelativeCursorPosition {
                    normalized: Some(Vec2::new(0.05, 0.)),
                    cursor_over: true,
                },
            ))
            .id();
        let click = |app: &mut App, button| {
            let mut input = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            input.reset_all();
            input.press(button);
            app.update();
            app.world().resource::<Session>().navigation.flag
        };
        app.world_mut().resource_mut::<Menu>().page = Page::Play;
        assert_eq!(click(&mut app, MouseButton::Left), None);
        app.world_mut().resource_mut::<Menu>().page = Page::Map;
        assert_eq!(click(&mut app, MouseButton::Left), Some([-1, -32]));
        app.world_mut()
            .entity_mut(board)
            .insert(RelativeCursorPosition {
                normalized: Some(Vec2::ZERO),
                cursor_over: false,
            });
        assert_eq!(click(&mut app, MouseButton::Left), Some([-1, -32]));
        assert_eq!(click(&mut app, MouseButton::Right), None);
    }

    #[test]
    fn zoom_limits_and_pointer_match_the_marker_projection() {
        let mut zoom = Zoom::default();
        for step in [0, 1, 1, 1, -1, -1, -1, -1, -1] {
            zoom.scroll(step);
            let scale = zoom.scale(true);
            assert!([1, 2, 4, 8, 16].contains(&scale));
            assert_eq!(zoom.scale(false), 1);
            let p = pointed(scale, default(), IVec2::ZERO, Vec2::new(0.25, -0.125)).unwrap();
            assert_eq!(map_position(p, true, scale), Vec2::new(75., 37.5));
        }
        assert_eq!(zoom.scale(true), 16);
        let nav = Navigation {
            home: Some([10, 1, 25]),
            ..default()
        };
        assert_eq!(targets(nav), [None, None]);
    }

    #[test]
    fn distant_icons_keep_their_bearing_and_do_not_escape() {
        let d = IVec2::new(-62_500, 33_120);
        for big in [true, false] {
            let point = map_position(d, big, Zoom::default().scale(big));
            assert!(point.min_element() >= 3.9 && point.max_element() <= 96.1);
            let dir = (point - Vec2::splat(50.)).normalize();
            assert!(dir.dot(d.as_vec2().normalize()) > 0.99999);
            assert_eq!(
                map_position(IVec2::ZERO, big, Zoom::default().scale(big)),
                Vec2::splat(50.)
            );
        }
    }
}
