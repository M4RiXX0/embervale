//! North-up terrain map. Cache the terrain independently of the compass heading.
pub mod route;
use crate::{
    game::{Session, exploration::Exploration},
    menu::{Menu, Page},
    player::Player,
    world::{Biome, Block, World},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::CursorOptions,
};
const SIZE: usize = 160;
const HALF: i32 = SIZE as i32 / 2;
#[derive(Resource)]
pub(super) struct MapTexture([Handle<Image>; 2]);
#[derive(Component)]
pub(super) struct MapArrow;
#[derive(Component)]
pub(super) struct Minimap(bool);
#[derive(Component)]
pub(super) struct MapLabel;
#[derive(Component)]
pub(super) struct BiomeLabel;
#[derive(Component)]
pub(super) struct BiomeIcon;
#[derive(Component)]
pub(super) struct Clock;

#[derive(Default)]
pub(super) struct LastMap {
    center: Option<IVec2>,
    caption_pos: Option<IVec3>,
    revision: u64,
    scale: i32,
    samples: Vec<Option<(i32, Block, Biome)>>,
    pixels: Vec<u8>,
    pending_pixels: bool,
}
pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    let mut image = Image::new_fill(
        Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    let handles = [images.add(image.clone()), images.add(image)];
    commands.insert_resource(MapTexture(handles.clone()));
    let arrow = images.add(arrow_image());
    let icons = route::icons(&mut images);
    let font = TextFont {
        font: assets.load("ui/menu/Lato-Bold.ttf"),
        font_size: 16.,
        ..default()
    };
    for big in [false, true] {
        let size = if big { Val::VMin(72.) } else { px(144) };
        let radius = if big { px(14) } else { percent(50) };
        commands
            .spawn((
                Minimap(big),
                Visibility::Hidden,
                GlobalZIndex(15),
                Node {
                    position_type: PositionType::Absolute,
                    width: if big { percent(100) } else { size },
                    height: if big { percent(100) } else { size },
                    right: if big { px(0) } else { px(20) },
                    top: if big { px(0) } else { px(20) },
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: px(10),
                    ..default()
                },
                BackgroundColor(if big {
                    Color::srgba(0.01, 0.03, 0.08, 0.88)
                } else {
                    Color::NONE
                }),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: size,
                        height: size,
                        flex_shrink: 0.,
                        padding: UiRect::all(px(5)),
                        border: UiRect::all(px(2)),
                        ..default()
                    },
                    BorderColor::all(crate::theme::LINE),
                    BackgroundColor(crate::theme::INSET),
                    BorderRadius::all(radius),
                    BoxShadow::new(Color::BLACK.with_alpha(0.55), px(0), px(3), px(3), px(9)),
                ))
                .with_children(|frame| {
                    let mut board = frame.spawn((
                        ImageNode::new(handles[big as usize].clone()),
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BorderRadius::all(radius),
                    ));
                    if big {
                        board.insert((route::Board, bevy::ui::RelativeCursorPosition::default()));
                    }
                    board
                        .with_children(|pins| route::pins(pins, big, &icons))
                        .with_child((
                            MapArrow,
                            ImageNode::new(arrow.clone()),
                            Node {
                                position_type: PositionType::Absolute,
                                left: percent(43.75),
                                top: percent(43.75),
                                width: percent(12.5),
                                height: percent(12.5),
                                ..default()
                            },
                        ));
                    for (dir, x, y) in [
                        ("N", 50., 6.),
                        ("E", 94., 50.),
                        ("S", 50., 94.),
                        ("W", 6., 50.),
                    ] {
                        frame
                            .spawn((
                                BackgroundColor(crate::theme::GLASS),
                                BorderRadius::MAX,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: percent(x),
                                    top: percent(y),
                                    margin: UiRect {
                                        left: px(-11),
                                        top: px(-11),
                                        ..default()
                                    },
                                    width: px(22),
                                    height: px(22),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                            ))
                            .with_child((
                                Text::new(dir),
                                font.clone(),
                                TextColor(if dir == "N" {
                                    crate::theme::GOLD
                                } else {
                                    Color::WHITE
                                }),
                            ));
                    }
                });
                if big {
                    p.spawn((
                        MapLabel,
                        Text::default(),
                        font.clone(),
                        TextColor(Color::WHITE),
                    ));
                    route::legend(p, &icons, &font);
                } else {
                    p.spawn((
                        crate::hud::plate(),
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(152),
                            max_width: px(190),
                            padding: UiRect::axes(px(11), px(6)),
                            column_gap: px(7),
                            align_items: AlignItems::Center,
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                    ))
                    .with_children(|line| {
                        line.spawn((BiomeIcon, ImageNode::default(), crate::hud::square(23.)));
                        line.spawn((
                            BiomeLabel,
                            Text::default(),
                            font.clone(),
                            TextColor(crate::hud::GOLD),
                            TextLayout::new_with_justify(Justify::Center),
                        ));
                    });
                    p.spawn((
                        Clock,
                        Text::default(),
                        TextFont {
                            font_size: 15.,
                            ..font.clone()
                        },
                        TextColor(Color::WHITE),
                        TextLayout::new(Justify::Center, LineBreak::NoWrap),
                        crate::hud::plate(),
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(196),
                            // Grow to the left for long month names and later years.
                            right: px(-6),
                            min_width: px(156),
                            padding: UiRect::axes(px(10), px(4)),
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                    ));
                }
            });
    }
}

pub fn clock(
    sun: Res<crate::lighting::SolarTime>,
    locale: Res<crate::i18n::Locale>,
    mut label: Single<(&mut Text, &mut TextColor), With<Clock>>,
    mut last: Local<Option<(u16, bool, u32)>>,
) {
    let now = (sun.minutes(), sun.moving(), sun.day());
    if *last == Some(now) && !locale.is_changed() {
        return;
    }
    *last = Some(now);
    let (minutes, running, _) = now;
    let key = sun.phase_key();
    let (text, color) = &mut *label;
    text.0 = format!(
        "{}  {:02}:{:02}{}\n{}",
        locale.text(key),
        minutes / 60,
        minutes % 60,
        if running { "" } else { "  II" },
        sun.date(&locale)
    );
    color.0 = if sun.night() {
        Color::srgb(0.65, 0.87, 1.)
    } else {
        crate::hud::GOLD
    };
}
fn tint(b: Block, biome: Biome) -> [u8; 3] {
    match b {
        Block::Grass | Block::Tuft => match biome {
            Biome::Marsh => [92, 136, 82],
            Biome::Alpine => [153, 170, 116],
            Biome::Hollow => [84, 150, 161],
            Biome::Taiga => [51, 122, 98],
            Biome::Grove => [154, 188, 77],
            Biome::Forest => [68, 137, 68],
            _ => [102, 164, 65],
        },
        Block::Leaves => [41, 110, 51],
        Block::BirchLeaves => [133, 177, 53],
        Block::SpruceLeaves => [22, 83, 64],
        Block::Snow => [225, 241, 255],
        Block::Sand | Block::Sandstone => [239, 207, 137],
        Block::Dirt => {
            let soil = biome.soil_tint();
            std::array::from_fn(|i| ([148u16, 103, 63][i] * u16::from(soil[i]) / 255) as u8)
        }
        Block::Granite => [174, 131, 117],
        Block::Bedrock => [40, 45, 60],
        Block::Basalt => [69, 68, 87],
        Block::Slate => [86, 109, 133],
        Block::Limestone => [205, 194, 162],
        Block::Stone | Block::Pebble | Block::Flint => [145, 153, 167],
        Block::Planks => [214, 153, 77],
        Block::Bricks => [196, 85, 56],
        Block::Chest | Block::LargeChest => [255, 201, 57],
        Block::ToolBench => [210, 140, 71],
        Block::Armorer => [180, 193, 212],
        Block::Hearth | Block::Campfire => [228, 107, 55],
        _ => [113, 77, 46],
    }
}
fn put(data: &mut [u8], x: usize, y: usize, color: [u8; 3]) {
    let i = (y * SIZE + x) * 4;
    data[i..i + 3].copy_from_slice(&color);
    data[i + 3] = 255;
}
// A black sample must not even query the generator. This also keeps an
// unexplored large map cheap to open, regardless of the zoom level.
fn surveyed(world: &World, explored: &Exploration, p: IVec2) -> Option<(i32, Block, Biome)> {
    if explored.known(world.settings, p) {
        world.map_surface(p)
    } else {
        None
    }
}

impl LastMap {
    fn terrain(&mut self, world: &World, explored: &Exploration, center: IVec2, scale: i32) {
        let delta = center - self.center.unwrap_or(center);
        let shift = delta / scale;
        let n = SIZE as i32;
        let reuse = self.scale == scale
            && self.center.is_some()
            && shift * scale == delta
            && shift.abs().max_element() < n;
        self.samples.resize(SIZE * SIZE, None);
        self.pixels.resize(SIZE * SIZE * 4, 0);
        // Move the entire overlap in place. Entries wrapped into adjacent rows
        // by this linear move are overwritten in the exposed strips below.
        if reuse && shift != IVec2::ZERO {
            let offset = shift.x + n * shift.y;
            let src = offset.max(0) as usize;
            let dst = (-offset).max(0) as usize;
            let end = SIZE * SIZE - dst;
            self.samples.copy_within(src..end, dst);
            self.pixels.copy_within(src * 4..end * 4, dst * 4);
        }
        let origin = center - IVec2::splat(HALF * scale);
        if !reuse {
            let pool = bevy::tasks::ComputeTaskPool::try_get().map(|pool| &**pool);
            self.fill(world, explored, origin, scale, pool);
        }

        if !reuse || shift != IVec2::ZERO {
            for y in 0..n {
                let old_y = y + shift.y;
                // Shading depends on the left and top neighbours. Refresh both
                // the old and new borders, as well as newly exposed strips.
                let (left, right) = if reuse && y > 0 && (1..n).contains(&old_y) {
                    ((1 - shift.x).max(1), (n - shift.x).min(n))
                } else {
                    (0, 0)
                };
                for x in (0..left).chain(right..n) {
                    let pos = origin + IVec2::new(x, y) * scale;
                    if reuse && (!(0..n).contains(&old_y) || !(0..n).contains(&(x + shift.x))) {
                        self.samples[(y * n + x) as usize] = surveyed(world, explored, pos);
                    }
                    self.paint(x, y, pos, scale);
                }
            }
        }
        if reuse && self.revision != explored.revision {
            // New discoveries can uncover pixels in the cached interior.
            // Recompute only those samples and their two downslope neighbours.
            for y in 0..n {
                for x in 0..n {
                    let i = (y * n + x) as usize;
                    if self.samples[i].is_none()
                        && let Some(sample) =
                            surveyed(world, explored, origin + IVec2::new(x, y) * scale)
                    {
                        self.samples[i] = Some(sample);
                        self.repaint(x, y, origin, scale);
                    }
                }
            }
        }
        if reuse && !world.map_dirty.is_empty() {
            self.update_edits(world, explored, origin, scale);
        }
        self.revision = explored.revision;
        self.scale = scale;
        self.center = Some(center);
    }

    /// Build the initial grid in disjoint bands. Each worker uses the same
    /// immutable world and its own terrain caches. Shade only after joining.
    fn fill(
        &mut self,
        world: &World,
        explored: &Exploration,
        origin: IVec2,
        scale: i32,
        pool: Option<&bevy::tasks::TaskPool>,
    ) {
        let sample = |start: usize, cells: &mut [Option<(i32, Block, Biome)>]| {
            for (i, cell) in cells.iter_mut().enumerate() {
                let p = IVec2::new((i % SIZE) as i32, (start + i / SIZE) as i32);
                *cell = surveyed(world, explored, origin + p * scale);
            }
        };
        if let Some(pool) = pool.filter(|p| p.thread_num() > 1) {
            let rows = SIZE.div_ceil(pool.thread_num() * 2);
            pool.scope(|scope| {
                for (band, cells) in self.samples.chunks_mut(SIZE * rows).enumerate() {
                    scope.spawn(async move { sample(band * rows, cells) });
                }
            });
        } else {
            sample(0, &mut self.samples);
        }
    }

    fn update_edits(&mut self, world: &World, explored: &Exploration, origin: IVec2, scale: i32) {
        let n = SIZE as i32;
        let width = world.settings.radius * 2;
        // A small torus can repeat many times on screen. Only copies on
        // actual sample coordinates contribute to the two-block map.
        let offsets = |d: i32| {
            let (start, step) = if world.settings.wrap {
                (d.rem_euclid(width), width)
            } else {
                (if d < 0 { n * scale } else { d }, n * scale)
            };
            (start..n * scale)
                .step_by(step as usize)
                .filter(|value| value % scale == 0)
                .map(|value| value / scale)
        };
        for &p in &world.map_dirty {
            if !explored.known(world.settings, p) {
                continue;
            }
            let delta = p - origin;
            let mut sample = None;
            for y in offsets(delta.y) {
                for x in offsets(delta.x) {
                    self.pending_pixels = true;
                    self.samples[y as usize * SIZE + x as usize] =
                        *sample.get_or_insert_with(|| world.map_surface(p));
                    self.repaint(x, y, origin, scale);
                }
            }
        }
    }

    fn repaint(&mut self, x: i32, y: i32, origin: IVec2, scale: i32) {
        for (a, b) in [(x, y), (x + 1, y), (x, y + 1)] {
            if a < SIZE as i32 && b < SIZE as i32 {
                self.paint(a, b, origin + IVec2::new(a, b) * scale, scale);
            }
        }
    }

    fn paint(&mut self, x: i32, y: i32, pos: IVec2, scale: i32) {
        let i = y as usize * SIZE + x as usize;
        let sample = self.samples[i];
        let mut color = [0; 3];
        if let Some((height, b, biome)) = sample {
            let neighbor = |i: usize| self.samples[i].map_or(height, |(h, _, _)| h);
            let slope = if x > 0 && y > 0 {
                2 * height - neighbor(i - 1) - neighbor(i - SIZE)
            } else {
                0
            };
            let light = (slope * 11).clamp(-39, 38) + (height / 2).clamp(-8, 12);
            color = tint(b, biome).map(|v| (v as i32 + light).clamp(0, 255) as u8);
            if matches!(biome, Biome::Lake | Biome::Ocean) {
                let depth = crate::world::SEA - 1 - height;
                if depth > 0 {
                    color = match depth {
                        1 => [49, 191, 191],
                        2..=4 => [26, 142, 191],
                        5..=15 => [23, 83, 155],
                        16..=63 => [19, 61, 124],
                        _ => [13, 36, 84],
                    };
                }
            }
            let grid = 16 * scale;
            if scale > 1 && (pos.x.rem_euclid(grid) < scale || pos.y.rem_euclid(grid) < scale) {
                color = color.map(|v| v.saturating_add(16));
            }
        }
        put(&mut self.pixels, x as usize, y as usize, color);
    }
}
// Only this sprite rotates. Looking around never reallocates the map texture.
fn arrow_image() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: 80,
            height: 80,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    for (i, pixel) in image
        .data
        .as_mut()
        .unwrap()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let d = (39.5 - (i / 80) as f32) * 0.25;
        let side = ((i % 80) as f32 - 39.5).abs() * 0.25;
        let edge = (d + side * 2. - 7.).max(-d - side * 0.52 - 2.);
        if edge <= 2. {
            *pixel = if edge > 0. {
                [9, 20, 37, 255]
            } else {
                [255, 252, 224, 255]
            };
        }
    }
    image
}
fn heading(yaw: f32) -> UiTransform {
    UiTransform::from_rotation(Rot2::radians(-yaw))
}
#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    session: Res<Session>,
    menu: Res<Menu>,
    cursor: Single<&CursorOptions>,
    mut world: ResMut<World>,
    camera: Single<&Transform, With<Player>>,
    texture: Res<MapTexture>,
    mut images: ResMut<Assets<Image>>,
    mut roots: Query<(&Minimap, &mut Visibility)>,
    mut maps: Local<[LastMap; 2]>,
    mut arrows: Query<&mut UiTransform, With<MapArrow>>,
    mut label: Single<&mut Text, With<MapLabel>>,
    assets: Res<AssetServer>,
    mut icon: Single<&mut ImageNode, With<BiomeIcon>>,
    mut biome: Single<&mut Text, (With<BiomeLabel>, Without<MapLabel>)>,
    locale: Res<crate::i18n::Locale>,
    controls: Res<crate::Controls>,
) {
    let big = menu.page == Page::Map;
    let visible = !session.menu && (big || (!menu.hide_hud && !cursor.visible));
    for (map, mut vis) in &mut roots {
        vis.set_if_neq(if visible && big == map.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !visible {
        if session.menu {
            for map in maps.iter_mut() {
                map.center = None;
            }
        }
        return;
    }
    let pos = camera.translation.floor().as_ivec3();
    let center = pos.xz();
    let yaw = (-camera.right().z).atan2(camera.right().x);
    for mut arrow in &mut arrows {
        arrow.set_if_neq(heading(yaw));
    }
    let scale = menu.map_zoom.scale(big);
    let explored = &session.exploration;
    if !world.map_dirty.is_empty() {
        // Keep the hidden grid up to date without uploading it until opened.
        let hidden = &mut maps[(!big) as usize];
        if let Some(at) = hidden.center {
            let scale = hidden.scale;
            hidden.update_edits(&world, explored, at - IVec2::splat(HALF * scale), scale);
        }
    }
    let last = &mut maps[big as usize];
    let key = world.biome_key(center);
    let name = locale.text(key);
    if biome.0 != name {
        biome.0 = name.to_owned();
        icon.image = assets.load(format!("ui/hud/{}.png", key.trim_start_matches("biome.")));
    }
    if last.center != Some(center)
        || last.scale != scale
        || last.revision != explored.revision
        || !world.map_dirty.is_empty()
    {
        last.terrain(&world, explored, center, scale);
        last.pending_pixels = true;
        // Draining this display-only queue does not change terrain.
        world.bypass_change_detection().map_dirty.clear();
    }
    if last.pending_pixels
        && let Some(image) = images.get_mut(&texture.0[big as usize])
        && let Some(data) = image.data.as_mut()
    {
        data.copy_from_slice(&last.pixels);
        last.pending_pixels = false;
    }
    if big
        && (last.caption_pos != Some(pos)
            || menu.is_changed()
            || locale.is_changed()
            || controls.is_changed()
            || label.0.is_empty())
    {
        last.caption_pos = Some(pos);
        let caption = format!(
            "{}    ·    X {}   Y {}   Z {}    ·    {} × {} {}    ·    {} / Esc",
            name,
            pos.x,
            pos.y,
            pos.z,
            SIZE * scale as usize,
            SIZE * scale as usize,
            locale.text("map.scale"),
            controls.label(crate::Key::Map, &locale)
        );
        if label.0 != caption {
            label.0 = caption;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_terrain_stays_black_after_an_edit_then_appears_when_visited() {
        let mut world = World::generate(9, default());
        let mut explored = Exploration::default();
        explored.visit(world.settings, IVec2::ZERO);
        let mut map = LastMap::default();
        let target = IVec2::new(192, 24);
        let i = 86 * SIZE + 128;
        map.terrain(&world, &explored, IVec2::ZERO, 4);
        assert!(map.samples[i].is_none());
        assert_eq!(&map.pixels[i * 4..i * 4 + 4], &[0, 0, 0, 255]);
        world.set(IVec3::new(target.x, 456, target.y), Some(Block::Bricks));
        map.terrain(&world, &explored, IVec2::ZERO, 4);
        world.map_dirty.clear();
        assert_eq!(&map.pixels[i * 4..i * 4 + 4], &[0, 0, 0, 255]);
        explored.visit(world.settings, target);
        map.terrain(&world, &explored, IVec2::ZERO, 4);
        assert_eq!(map.samples[i].unwrap().1, Block::Bricks);
        let mut fresh = LastMap::default();
        fresh.terrain(&world, &explored, IVec2::ZERO, 4);
        assert_eq!(map.pixels, fresh.pixels);
        assert_eq!(map.samples, fresh.samples);
    }

    fn visited(world: &World) -> Exploration {
        let mut e = Exploration::default();
        e.visit(world.settings, IVec2::ZERO);
        e
    }

    #[test]
    fn edits_and_movement_keep_north_up() {
        let mut world = World::default();
        let mut map = LastMap::default();
        let pos = IVec3::new(1, 5, -2);
        world.set(pos, Some(Block::Bricks));
        let at = |x: usize, y: usize| y * SIZE + x;
        map.terrain(&world, &visited(&world), IVec2::ZERO, 1);
        assert_eq!(
            map.samples[at(81, 78)],
            Some((5, Block::Bricks, Biome::Meadow))
        );
        world.map_dirty.clear();
        map.terrain(&world, &visited(&world), IVec2::X, 1);
        assert_eq!(
            map.samples[at(80, 78)],
            Some((5, Block::Bricks, Biome::Meadow))
        );
        world.set(pos, None);
        map.terrain(&world, &visited(&world), IVec2::X, 1);
        assert_eq!(map.samples[at(80, 78)], None);
    }
    #[test]
    fn parallel_map_samples_match_sequential_and_sparse_edits() {
        let pool = bevy::tasks::TaskPoolBuilder::new().num_threads(3).build();
        for wrap in [true, false] {
            let mut w = World::generate(123, crate::world::Settings { radius: 61, wrap });
            let center = IVec2::new(-59, 58);
            let scale = 2;
            let mut map = LastMap::default();
            map.terrain(&w, &visited(&w), center, scale);
            let mut parallel = LastMap::default();
            parallel.samples.resize(SIZE * SIZE, None);
            parallel.fill(
                &w,
                &visited(&w),
                center - IVec2::splat(HALF * scale),
                scale,
                Some(&pool),
            );
            assert_eq!(map.samples, parallel.samples);
            for (x, z) in [(-59, 58), (-57, 58), (59, -60), (-58, 57)] {
                w.set(IVec3::new(x, 199, z), Some(Block::Bricks));
            }
            map.terrain(&w, &visited(&w), center, scale);
            let mut reference = LastMap::default();
            reference.terrain(&w, &visited(&w), center, scale);
            assert_eq!(map.samples, reference.samples);
            assert_eq!(map.pixels, reference.pixels);
        }
    }

    #[test]
    fn hidden_map_only_needs_an_upload_after_a_sampled_column_changes() {
        let mut world = World::generate(
            9,
            crate::world::Settings {
                radius: 37,
                wrap: true,
            },
        );
        let mut map = LastMap::default();
        map.terrain(&world, &visited(&world), IVec2::ZERO, 2);
        map.pending_pixels = false;
        let origin = IVec2::splat(-HALF * 2);
        world.set(IVec3::new(1, 200, 1), Some(Block::Bricks));
        map.update_edits(&world, &visited(&world), origin, 2);
        assert!(!map.pending_pixels);
        world.map_dirty.clear();
        world.set(IVec3::new(0, 200, 0), Some(Block::Hearth));
        map.update_edits(&world, &visited(&world), origin, 2);
        assert!(map.pending_pixels);
        world.map_dirty.clear();
        let mut reference = LastMap::default();
        reference.terrain(&world, &visited(&world), IVec2::ZERO, 2);
        assert_eq!(map.samples, reference.samples);
        assert_eq!(map.pixels, reference.pixels);
    }

    #[test]
    fn west_facing_arrow_points_left() {
        let v = heading(std::f32::consts::FRAC_PI_2).rotation * Vec2::NEG_Y;
        assert!(v.abs_diff_eq(Vec2::NEG_X, 0.001));
    }
    #[test]
    fn shifted_cache_matches_fresh_map_at_borders_and_after_edits() {
        let mut world = World::generate(
            9,
            crate::world::Settings {
                radius: 37,
                wrap: true,
            },
        );
        let mut map = LastMap::default();
        for (x, z, scale) in [
            (0, 0, 1),
            (0, 1, 1),
            (1, 2, 1),
            (-1, 4, 1),
            (-1, -1, 1),
            (2, -2, 1),
            (161, 0, 1),
            (2, 0, 1),
            (500, 500, 2),
            (502, 500, 2),
            (502, 498, 2),
            (505, 501, 2),
        ] {
            if x == -1 {
                world.set(IVec3::new(0, 51, 2), Some(Block::Bricks));
            }
            let center = IVec2::new(x, z);
            map.terrain(&world, &visited(&world), center, scale);
            world.map_dirty.clear();
            let mut reference = LastMap::default();
            reference.terrain(&world, &visited(&world), center, scale);
            assert!(reference.samples == map.samples, "samples {center}");
            assert!(reference.pixels == map.pixels, "pixels {center}");
        }
    }
}
