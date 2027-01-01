//! A periodic density field shared by sky, land and water. Sampling a small
//! filtered volume is much cheaper than evaluating turbulence at every ray step.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::AsyncComputeTaskPool,
};

#[derive(Resource)]
pub struct Volume(pub Handle<Image>);

const SIDE: usize = 192;
const LAYERS: usize = 32;

fn smooth(x: f32) -> f32 {
    let a = x.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

// A lattice wraps horizontally. Each octave gets an independent seed.
struct Noise {
    cells: usize,
    values: Vec<f32>,
}

impl Noise {
    fn new(cells: usize, layers: usize, seed: u32) -> Self {
        let values = (0..(layers + 1) * cells * cells)
            .map(|i| crate::world::hash(seed, i as i32, 0) as f32 / u32::MAX as f32)
            .collect();
        Self { cells, values }
    }

    fn sample(&self, uv: Vec2, y: f32) -> f32 {
        let p = uv * self.cells as f32;
        let x = p.x.floor() as usize % self.cells;
        let z = p.y.floor() as usize % self.cells;
        let x1 = (x + 1) % self.cells;
        let z1 = (z + 1) % self.cells;
        let t = p.fract();
        let a = smooth(t.x);
        let b = smooth(t.y);
        let layer = |j: usize| {
            let at = |i: usize, k: usize| self.values[(j * self.cells + k) * self.cells + i];
            at(x, z)
                .lerp(at(x1, z), a)
                .lerp(at(x, z1).lerp(at(x1, z1), a), b)
        };
        let j = y.floor() as usize;
        layer(j).lerp(layer(j + 1), smooth(y.fract()))
    }
}

struct Weather {
    banks: Noise,
    billows: Noise,
    curl: Noise,
    detail: Noise,
}

impl Weather {
    fn new() -> Self {
        Self {
            banks: Noise::new(6, 1, 421),
            billows: Noise::new(15, 2, 865),
            curl: Noise::new(33, 4, 5637),
            detail: Noise::new(73, 8, 83),
        }
    }

    // Jittered ellipsoid centres form rounded towers above the flatter base.
    // Reuse horizontal offsets throughout each vertical column.
    fn towers(uv: Vec2) -> [(f32, f32); 9] {
        const GRID: i32 = 19;
        let p = uv * GRID as f32;
        let cell = p.floor().as_ivec2();
        std::array::from_fn(|i| {
            let neighbor = cell + IVec2::new(i as i32 % 3 - 1, i as i32 / 3 - 1);
            let seed =
                crate::world::hash(67, neighbor.x.rem_euclid(GRID), neighbor.y.rem_euclid(GRID));
            let jitter = Vec2::new((seed & 255) as f32, ((seed >> 8) & 255) as f32);
            let center = neighbor.as_vec2() + 0.1 + jitter * (0.8 / 255.);
            let radius = 0.52 + ((seed >> 16) & 255) as f32 * (0.46 / 255.);
            let height = 0.24 + (seed >> 24) as f32 * (0.4 / 255.);
            (1. - p.distance_squared(center) / (radius * radius), height)
        })
    }

    // R describes cloud density. G is a soft approximation to incoming
    // skylight based on how much of the cloud is above the sample.
    fn column(&self, uv: Vec2) -> [[u8; 2]; LAYERS] {
        let mut result = [[0; 2]; LAYERS];
        let bank = self.banks.sample(uv, 0.);
        let towers = Self::towers(uv);
        let mut above = 0.0_f32;
        for j in (0..LAYERS).rev() {
            let y = (j as f32 + 0.5) / LAYERS as f32;
            let billow = self.billows.sample(uv, y * 1.8);
            let curl = self.curl.sample(uv, y * 3.8);
            let fine = self.detail.sample(uv, y * 7.8);
            let crown = towers.iter().fold(0.0_f32, |best, &(r, height)| {
                let offset = (y - height) * 2.25;
                best.max(r - offset * offset)
            });
            let envelope = smooth(y * 6.) * smooth((1. - y) * 2.35);
            let field = 0.50 * bank + 0.19 * billow + 0.19 * curl + 0.13 * fine + 0.22 * crown;
            let density = ((field - 0.34) * 1.93 * envelope).clamp(0., 1.);
            let light = 1. / (1. + 0.32 * above);
            result[j] = [(density * 255.).round() as u8, (light * 255.).round() as u8];
            above += smooth((density - 0.38) * 4.);
        }
        result
    }
}

fn bake() -> Vec<u8> {
    let weather = Weather::new();
    let mut data = vec![0; SIDE * SIDE * LAYERS * 2];
    // Pack X, height and Z in that order. Each worker writes disjoint slices.
    AsyncComputeTaskPool::get().scope(|scope| {
        for (z, slab) in data.chunks_mut(SIDE * LAYERS * 2).enumerate() {
            let weather = &weather;
            scope.spawn(async move {
                for x in 0..SIDE {
                    let uv = (Vec2::new(x as f32, z as f32) + 0.5) / SIDE as f32;
                    let column = weather.column(uv);
                    for (y, pair) in column.iter().enumerate() {
                        let i = (y * SIDE + x) * 2;
                        slab[i..i + 2].copy_from_slice(pair);
                    }
                }
            });
        }
    });
    data
}

pub fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let data = crate::paths::baked_pixels(
        &crate::paths::data().join(".cache/weather.rg8"),
        (1u8, SIDE, LAYERS),
        SIDE * SIDE * LAYERS * 2,
        bake,
    );
    let mut image = Image::new(
        Extent3d {
            width: SIDE as u32,
            height: LAYERS as u32,
            depth_or_array_layers: SIDE as u32,
        },
        TextureDimension::D3,
        data,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    commands.insert_resource(Volume(images.add(image)));
}

#[test]
fn cloud_field_tiles_horizontally_and_has_clear_vertical_edges() {
    let weather = Weather::new();
    let mut densest = 0;
    for z in 0..24 {
        let uv = Vec2::new(0.25, z as f32 / 32.);
        let c = weather.column(uv);
        assert_eq!(c, weather.column(uv + Vec2::X));
        assert_eq!(c, weather.column(uv + Vec2::Y));
        assert!(c[0][0] < 10 && c[LAYERS - 1][0] < 10);
        densest = densest.max(c.iter().map(|v| v[0]).max().unwrap());
    }
    assert!(densest > 150);
}
