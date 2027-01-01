//! Small, shared UI textures. All gradients and the pixel emblem are baked
//! once on startup, never computed in a per-fragment, full-screen shader.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

fn raster(width: u32, height: u32, draw: impl Fn(Vec2) -> [u8; 4]) -> Image {
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            bytes.extend_from_slice(&draw(at));
        }
    }
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(super) fn edge() -> Image {
    raster(320, 180, |at| {
        let v = at / Vec2::new(160., 90.) - Vec2::ONE;
        let edge = (v.x.powi(4) + v.y.powi(4)).sqrt();
        // Uneven rays break up the inner edge. The reticle stays clear.
        let a = v.y.atan2(v.x);
        let ray = ((a * 27.).sin() * (a * 83.).cos()).abs().powi(5);
        let opacity = ((edge - 0.14) * (0.86 + 0.18 * (a * 15.).sin() + 0.65 * ray)).clamp(0., 1.);
        [255, 255, 255, (255. * opacity) as u8]
    })
}

pub(super) fn veil() -> Image {
    raster(256, 144, |at| {
        let v = at / Vec2::new(128., 72.) - Vec2::ONE;
        let center = (-v.x * v.x * 6. - v.y * v.y * 1.1).exp();
        let rim = v.length_squared() * 0.5;
        let scarlet = ((v.y + 0.9).powi(2) * -10.).exp();
        [
            12 + (scarlet * 45.) as u8,
            13 + (center * 6.) as u8,
            26 + (center * 10.) as u8,
            (147. + 78. * center + 99. * rim).min(250.) as u8,
        ]
    })
}

pub(super) fn spark() -> Image {
    raster(48, 48, |at| {
        let p = (at / 24. - Vec2::ONE).abs();
        let halo = (-6.5 * p.length_squared()).exp();
        let core = (1. - (p.x.sqrt() + p.y.sqrt()).powi(2)).max(0.);
        [
            255,
            255,
            255,
            (255. * (0.39 * halo + 2.8 * core).min(1.)) as u8,
        ]
    })
}

// A split ember suspended between two fans of gilded feathers.
pub(super) fn crest() -> Image {
    let mut image = raster(228, 76, |at| {
        let p = at - Vec2::new(114., 38.);
        let (x, y) = (p.x.abs(), p.y);
        let d = p.length();
        let light = [255, 243, 188, 255];
        let gold = [242, 178, 88, 255];
        let copper = [171, 82, 46, 255];
        let mut ink = [253, 78, 32, (125. * (-d * d / 520.).exp()) as u8];
        if (d - 29.5).abs() < 0.58 || ((d - 25.5).abs() < 0.55 && y.abs() > 8.) {
            ink = gold
        }
        if (d - 33.).abs() < 1.4 && (p.y.atan2(p.x) * 12.).sin().abs() < 0.18 {
            ink = light
        }
        for (u, v, r) in [
            (0., 32., 6.),
            (0., -33., 5.),
            (36., 0., 4.),
            (76., -22., 4.),
            (66., 11., 3.),
            (95., -6., 3.),
        ] {
            if ((x - u).abs().sqrt() + (y - v).abs().sqrt()).powi(2) < r + 1. {
                ink = light
            }
        }
        if (37.0..111.).contains(&x) && y.abs() < 0.6 {
            ink = gold
        }
        if (42.0..88.).contains(&x) && (y - 3.5).abs() < 0.4 {
            ink = copper
        }
        for i in 0..4 {
            let t = i as f32;
            let f = (x - 19.) / (75. - 12. * t);
            let edge = y - (10. + 4.8 * t - f * (8. - t) - f * f * (33. - 6. * t));
            if (0.0..1.).contains(&f) && edge >= 0. && edge < (8.5 - 0.6 * t) * (1. - f).sqrt() {
                ink = if edge < 1.4 {
                    light
                } else if edge < 3.6 {
                    gold
                } else {
                    copper
                };
            }
        }
        let diamond = x / 17. + y.abs() / 25.;
        if diamond < 1. {
            let split = (p.x
                - if y < 0. {
                    -0.5 * y - 4.
                } else {
                    -0.54 * y + 3.
                })
            .abs();
            ink = if split < 1.5 || (y.abs() < 1. && x < 4.) {
                [29, 16, 30, 255]
            } else if diamond > 0.89 {
                light
            } else if diamond > 0.79 {
                copper
            } else if x / 5. + y.abs() / 13. < 1. {
                [255, 215, 119, 255]
            } else if p.x < 0. && y < 0. {
                [255, 132, 78, 255]
            } else if p.x > 0. && y > 0. {
                [138, 26, 43, 255]
            } else {
                [235, 56, 41, 255]
            };
        }
        ink
    });
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}
