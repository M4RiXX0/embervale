//! Circular, high-resolution terrain minimap with a north-up map and a player heading marker.
use crate::{game::Session, player::Player, world::{Block, World}};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const SIZE: usize = 192;
const RADIUS: f32 = SIZE as f32 * 0.5;

#[derive(Resource)]
pub(super) struct MapTexture(Handle<Image>);

#[derive(Component)]
pub(super) struct Minimap;

#[derive(Default)]
pub(super) struct LastMap {
    center: Option<IVec2>,
    yaw: f32,
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    let image = Image::new_fill(
        Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let handle = images.add(image);
    commands.insert_resource(MapTexture(handle.clone()));
    commands
        .spawn((
            Minimap,
            Node {
                position_type: PositionType::Absolute,
                right: px(20),
                top: px(20),
                width: px(176),
                height: px(176),
                border: UiRect::all(px(3)),
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(Color::srgba(0.10, 0.16, 0.23, 0.98)),
            BorderRadius::all(percent(50)),
            BackgroundColor(Color::srgba(0.015, 0.025, 0.045, 0.96)),
            GlobalZIndex(5),
        ))
        .with_children(|parent| {
            parent.spawn((
                ImageNode::new(handle),
                Node { width: percent(100), height: percent(100), ..default() },
                BorderRadius::all(percent(50)),
            ));
            parent.spawn((
                Text::new("N"),
                TextFont { font: assets.load("ui/menu/Lato-Bold.ttf"), font_size: 16., ..default() },
                TextColor(Color::WHITE),
                TextShadow { offset: Vec2::ONE, color: Color::BLACK },
                Node {
                    position_type: PositionType::Absolute,
                    top: px(4),
                    left: percent(50),
                    margin: UiRect::left(px(-6)),
                    ..default()
                },
            ));
        });
}

fn tint(block: Option<Block>) -> [u8; 4] {
    let rgb = match block {
        Some(Block::Grass | Block::Tuft | Block::OakSapling | Block::BirchSapling | Block::SpruceSapling) => [78, 126, 75],
        Some(Block::Dirt) => [126, 91, 62],
        Some(Block::Stone | Block::Pebble) => [112, 119, 128],
        Some(Block::Wood | Block::Birch | Block::Spruce | Block::FallenX | Block::FallenZ) => [105, 78, 54],
        Some(Block::Leaves | Block::BirchLeaves | Block::SpruceLeaves) => [48, 101, 63],
        Some(Block::Planks | Block::Bricks | Block::Chest) => [151, 111, 73],
        Some(_) => [135, 117, 91],
        None => [27, 45, 68],
    };
    [rgb[0], rgb[1], rgb[2], 255]
}

fn put(data: &mut [u8], x: usize, y: usize, color: [u8; 4]) {
    let i = (y * SIZE + x) * 4;
    data[i..i + 4].copy_from_slice(&color);
}

fn draw(world: &World, position: Vec3, yaw: f32, data: &mut [u8]) {
    let center = position.floor().as_ivec3();
    let center_px = (SIZE / 2) as i32;
    let top = (center.y + 12).min(crate::world::MAX_Y);
    let bottom = (center.y - 24).max(crate::world::MIN_Y);
    let radius_sq = RADIUS * RADIUS;

    // One texel represents one world block: 192x192 blocks around the player.
    for py in 0..SIZE {
        for px in 0..SIZE {
            let dx = px as i32 - center_px;
            let dy = py as i32 - center_px;
            if (dx * dx + dy * dy) as f32 > radius_sq {
                continue;
            }
            let x = center.x + dx;
            let z = center.z - dy; // -Z (north) is the top edge of the map.
            let mut found = None;
            for y in (bottom..=top).rev() {
                if let Some(block) = world.block(IVec3::new(x, y, z))
                    && block.placeable()
                {
                    found = Some(block);
                    break;
                }
            }
            put(data, px, py, tint(found));
        }
    }

    // Player arrow points along the camera's -Z forward axis.
    let direction = Vec2::new(yaw.sin(), -yaw.cos());
    let side = Vec2::new(-direction.y, direction.x);
    let center = Vec2::splat(center_px as f32 - 0.5);
    for y in -8..=8 {
        for x in -8..=8 {
            let p = Vec2::new(x as f32, y as f32);
            let along = p.dot(direction);
            let across = p.dot(side).abs();
            let head = (2.0..=8.0).contains(&along) && across <= (8.5 - along) * 0.62;
            let tail = (-6.0..=2.0).contains(&along) && across <= 1.25;
            if head || tail {
                let px = (center.x + x as f32).round() as usize;
                let py = (center.y + y as f32).round() as usize;
                put(data, px, py, [255, 224, 155, 255]);
            }
        }
    }
    for y in -1..=1 {
        for x in -1..=1 {
            put(data, (center.x as i32 + x) as usize, (center.y as i32 + y) as usize, [20, 29, 42, 255]);
        }
    }
}

pub(super) fn update(
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    world: Res<World>,
    camera: Single<(&Transform, &Player)>,
    texture: Res<MapTexture>,
    mut images: ResMut<Assets<Image>>,
    mut root: Single<&mut Visibility, With<Minimap>>,
    mut last: Local<LastMap>,
) {
    let visible = !session.menu && !cursor.visible;
    root.set_if_neq(if visible { Visibility::Visible } else { Visibility::Hidden });
    if !visible {
        return;
    }
    let (transform, _) = *camera;
    let position = transform.translation;
    let center = position.xz().floor().as_ivec2();
    let yaw = transform.rotation.to_euler(EulerRot::YXZ).0;
    if last.center.is_some_and(|old| old.distance_squared(center) < 64)
        && (last.yaw - yaw).abs() < 0.15
    {
        return;
    }
    last.center = Some(center);
    last.yaw = yaw;
    if let Some(image) = images.get_mut(&texture.0)
        && let Some(data) = image.data.as_mut()
    {
        draw(&world, position, yaw, data);
    }
}
