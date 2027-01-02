//! Inventory projections use the same atlas and profiles as the placed models.
use super::*;
use crate::world::{Block, Hitbox, fixtures::Facing, pieces};

fn sample(atlas: &Image, tile: Tile, uv: [f32; 2], shade: f32, tint: [u8; 3]) -> [u8; 4] {
    let [x, y] = origin(tile as usize);
    let [w, h] = tile.extent();
    let pixel = |v: f32, n: usize| ((v * n as f32) as usize).min(n - 1);
    let offset = 4 * ((y + PAD + pixel(uv[1], h)) * WIDTH + x + PAD + pixel(uv[0], w));
    let rgba = &atlas.data.as_ref().unwrap()[offset..offset + 4];
    let mut out = [255; 4];
    for i in 0..3 {
        out[i] = (rgba[i] as f32 * shade * tint[i] as f32 / 255.) as u8;
    }
    out
}

pub(super) fn model(atlas: &Image, b: Block) -> Image {
    let width = if b == Block::LargeChest { 2. } else { 1. };
    let size = Vec3::new(width, if b.door() { 2. } else { 1. }, 1.);
    let normal = if b.hinged() {
        Vec3::new(0.31, 0.12, 1.)
    } else {
        Vec3::new(0.72, 0.64, 1.)
    }
    .normalize();
    let right = Vec3::Y.cross(normal).normalize();
    let up = normal.cross(right);
    let span = if b.hinged() {
        Vec3::new(size.x, size.y, 0.25)
    } else {
        size
    };
    let scale = right.abs().dot(span).max(up.abs().dot(span)) / (SPRITE - 2) as f32;
    let mut parts = Vec::new();
    if b.hinged() {
        pieces::panel(b, false, |part| parts.push(part));
    } else {
        parts.push(pieces::Part {
            bounds: Hitbox {
                min: Vec3::ZERO,
                max: size,
            },
            tile: Tile::ChestFront,
            tint: [255; 3],
            end: None,
        });
    }
    let mut rgba = vec![0; SPRITE * SPRITE * 4];
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = (i % SPRITE) as f32 + 0.5 - SPRITE as f32 * 0.5;
        let y = SPRITE as f32 * 0.5 - (i / SPRITE) as f32 - 0.5;
        let eye = size * 0.5 + normal * 3. + (right * x + up * y) * scale;
        let mut depth = 5.;
        for part in &parts {
            let Some((t, _, Some(axis))) = part.bounds.clip(eye, -normal, depth) else {
                continue;
            };
            depth = t;
            let p = eye - normal * t;
            let n = [IVec3::X, IVec3::Y, IVec3::Z][axis];
            let (tile, uv) = if b.chest() {
                let half = p.x >= 1. && width > 1.;
                Facing::South.chest_uv(b, half, n, p - Vec3::X * f32::from(half))
            } else {
                let uv = match axis {
                    0 => [1. - p.z, 1. - p.y.fract()],
                    1 => [p.x, p.z],
                    _ => [p.x, 1. - p.y.fract()],
                };
                (part.face(axis), uv)
            };
            *pixel = sample(atlas, tile, uv, [0.73, 1.15, 1.][axis], part.tint);
        }
    }
    sprite_image(rgba)
}

pub(super) fn backpack(large: bool) -> Image {
    // Layered leather, brass buckles, and a rolled blanket on the hiking pack.
    let mut rgba = vec![0; SPRITE * SPRITE * 4];
    let outline = [43, 27, 34];
    let seam = [91, 47, 37];
    let leather = if large { [132, 62, 43] } else { [169, 86, 40] };
    let flap = if large { [187, 95, 52] } else { [223, 142, 68] };
    let gold = [255, 202, 79];
    let mut rect = |x: usize, y: usize, w: usize, h: usize, c: [u8; 3]| {
        for y in 2 * y..2 * (y + h) {
            for x in 2 * x..2 * (x + w) {
                let i = (y * SPRITE + x) * 4;
                rgba[i..i + 3].copy_from_slice(&c);
                rgba[i + 3] = 255;
            }
        }
    };
    rect(11, 4, 10, 5, outline);
    rect(12, 5, 8, 2, flap);
    let x = if large { 4 } else { 6 };
    let w = 32 - 2 * x;
    rect(x, 10, w, 18, outline);
    rect(x + 2, 8, w - 4, 22, outline);
    rect(x + 1, 11, w - 2, 16, seam);
    rect(x + 2, 10, w - 4, 18, leather);
    rect(x + 3, 10, w - 6, 16, flap);
    rect(x + 3, 15, w - 6, 12, leather);
    rect(x + 1, 9, w - 2, 6, outline);
    rect(x + 2, 8, w - 4, 8, seam);
    rect(x + 2, 9, w - 4, 5, flap);
    rect(x + 3, 9, w - 6, 1, [251, 185, 108]);
    for a in [x + 4, 25 - x] {
        rect(a, 9, 3, 10, seam);
        rect(a, 9, 1, 6, leather);
        rect(a - 1, 13, 5, 4, outline);
        rect(a, 14, 3, 2, gold);
    }
    rect(10, 19, 12, 8, seam);
    rect(11, 21, 10, 5, leather);
    rect(10, 19, 12, 3, flap);
    rect(15, 21, 2, 2, gold);
    if large {
        for a in [1, 26] {
            rect(a, 16, 5, 11, outline);
            rect(a + 1, 17, 3, 9, leather);
            rect(a + 1, 18, 3, 2, flap);
        }
        rect(3, 3, 26, 6, outline);
        rect(4, 4, 24, 4, [55, 109, 102]);
        rect(5, 4, 22, 2, [118, 186, 148]);
        for a in [8, 21] {
            rect(a, 3, 3, 6, seam);
            rect(a + 1, 4, 1, 4, flap);
        }
    }
    sprite_image(rgba)
}
