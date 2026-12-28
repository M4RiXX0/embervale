//! Lightweight, north-up terrain minimap. The map is refreshed only after meaningful movement or rotation.
use crate::{game::Session, player::{Player, self}, world::{Block, World}};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};

const SIZE: usize = 64;
const RANGE: i32 = 32;

#[derive(Resource)]
struct MapTexture(Handle<Image>);

#[derive(Component)]
struct Minimap;

#[derive(Default)]
struct LastMap {
    center: Option<IVec2>,
    yaw: f32,
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = Image::new_fill(
        Extent3d { width: SIZE as u32, height: SIZE as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[8, 14, 24, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let handle = images.add(image);
    commands.insert_resource(MapTexture(handle.clone()));
    commands.spawn((
        Minimap,
        ImageNode::new(handle),
        Node {
            position_type: PositionType::Absolute,
            right: px(18),
            top: px(18),
            width: px(160),
            height: px(160),
            border: UiRect::all(px(2)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.82, 0.72, 0.52, 0.9)),
        BorderRadius::all(px(12)),
        BackgroundColor(Color::srgba(0.015, 0.025, 0.045, 0.88)),
        GlobalZIndex(5),
    ));
}

fn tint(block: Option<Block>) -> [u8; 4] {
    let rgb = match block {
        Some(Block::Grass | Block::Tuft | Block::OakSapling | Block::BirchSapling | Block::SpruceSapling) => [78, 126, 75],
        Some(Block::Dirt) => [126, 91, 62],
        Some(Block::Stone | Block::Pebble | Block::IronHelm) => [112, 119, 128],
        Some(Block::Wood | Block::Birch | Block::Spruce | Block::FallenX | Block::FallenZ) => [105, 78, 54],
        Some(Block::Leaves | Block::BirchLeaves | Block::SpruceLeaves) => [48, 101, 63],
        Some(Block::Planks | Block::Bricks | Block::Chest) => [151, 111, 73],
        Some(_) => [135, 117, 91],
        None => [27, 45, 68],
    };
    [rgb[0], rgb[1], rgb[2], 255]
}

fn put(data: &mut [u8], x: i32, y: i32, color: [u8; 4]) {
    if (0..SIZE as i32).contains(&x) && (0..SIZE as i32).contains(&y) {
        let i = (y as usize * SIZE + x as usize) * 4;
        data[i..i + 4].copy_from_slice(&color);
    }
}

fn draw(world: &World, position: Vec3, yaw: f32, data: &mut [u8]) {
    let center = position.floor().as_ivec3();
    for py in 0..SIZE {
        for px in 0..SIZE {
            let dx = px as i32 - SIZE as i32 / 2;
            let dz = py as i32 - SIZE as i32 / 2;
            let x = center.x + dx / 2;
            let z = center.z + dz / 2;
            let mut found = None;
            let top = (center.y + 12).min(crate::world::MAX_Y);
            let bottom = (center.y - 24).max(crate::world::MIN_Y);
            for y in (bottom..=top).rev() {
                if let Some(block) = world.block(IVec3::new(x, y, z)) {
                    if block.placeable() {
                        found = Some(block);
                        break;
                    }
                }
            }
            put(data, px as i32, py as i32, tint(found));
        }
    }

    // Player marker: a small gold arrow pointing along the camera's -Z forward axis.
    let direction = Vec2::new(yaw.sin(), -yaw.cos());
    let side = Vec2::new(-direction.y, direction.x);
    let center = Vec2::splat((SIZE / 2) as f32 - 0.5);
    for y in -7..=7 {
        for x in -7..=7 {
            let p = Vec2::new(x as f32, y as f32);
            let along = p.dot(direction);
            let across = p.dot(side).abs();
            let head = (2.0..=7.0).contains(&along) && across <= (7.5 - along) * 0.62;
            let tail = (-5.0..=2.0).contains(&along) && across <= 0.9;
            if head || tail {
                put(data, (center.x + x as f32).round() as i32, (center.y + y as f32).round() as i32, [255, 224, 155, 255]);
            }
        }
    }
    for y in -1..=1 {
        for x in -1..=1 {
            put(data, center.x as i32 + x, center.y as i32 + y, [20, 29, 42, 255]);
        }
    }
}

pub fn update(
    session: Res<Session>,
    cursor: Single<&CursorOptions>,
    world: Res<World>,
    camera: Single<(&Transform, &Player)>,
    texture: Res<MapTexture>,
    mut images: ResMut<Assets<Image>>,
    mut root: Single<&mut Visibility, With<Minimap>>,
    mut last: Local<LastMap>,
) {
    let visible = !session.menu && !cursor.visible && !session.stats.creative;
    root.set_if_neq(if visible { Visibility::Visible } else { Visibility::Hidden });
    if !visible {
        return;
    }
    let (transform, _) = *camera;
    let position = transform.translation;
    let center = position.xz().floor().as_ivec2();
    let yaw = transform.rotation.to_euler(EulerRot::YXZ).0;
    if last.center.is_some_and(|old| old.distance_squared(center) < 4)
        && (last.yaw - yaw).abs() < 0.10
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
