//! Grass, wildflowers and shrubs share the terrain atlas. The far layer
//! stores one camera-facing card per plant, independent of terrain LOD.
use super::*;

const GRASSES: [Tile; 3] = [Tile::MeadowGrass, Tile::BentGrass, Tile::WildOats];

// Only the texture determines alpha. Pack two geometry flags and a nonzero
// tip code (1 = stiff) into vertex alpha. See shaders/field.wgsl.
const BILLBOARD: u8 = 128;
const UNDERGROWTH: u8 = 64;

#[derive(Clone, Copy)]
struct Card {
    origin: Vec3,
    side: Vec3,
    height: f32,
    tile: Tile,
    tint: [u8; 3],
    tip: u8,
    flags: u8,
    flip: bool,
}

impl Buffers {
    fn card(&mut self, card: Card, field_mesh: bool) {
        let start = self.positions.len() as u32;
        let left = card.origin - card.side;
        let right = card.origin + card.side;
        let up = Vec3::Y * card.height;
        let root = card.tint.map(|v| (v as u16 * 7 / 10) as u8);
        for (i, v) in [left, left + up, right + up, right].into_iter().enumerate() {
            self.positions.push(v.to_array());
            let corner = if card.flip { 3 - i } else { i };
            self.uvs.push(packed_uv(card.tile.uv(corner)));
            let tip = matches!(i, 1 | 2);
            let [r, g, b] = if tip { card.tint } else { root };
            let tag = card.flags | if tip { card.tip } else { 0 };
            self.colors
                .push([r, g, b, if field_mesh { tag } else { 255 }]);
            if !field_mesh {
                self.normals.push(axis_normal(IVec3::Y));
            }
        }
        self.indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
    }

    pub(super) fn plant(
        &mut self,
        (p, size): (IVec3, Vec3),
        block: Block,
        biome: Biome,
        seed: u32,
        distant: bool,
        field_mesh: bool,
    ) {
        let bits = hash(seed ^ 0x6a2c83, p.x, p.z);
        let grass = block == Block::Tuft;
        let short = grass && size.y < 0.35;
        let tile = if grass {
            match bits % 12 {
                0..=4 => GRASSES[1],
                5 if biome == Biome::Meadow => GRASSES[2],
                _ => GRASSES[0],
            }
        } else {
            block.tile(IVec3::Y)
        };
        let mut tint = if matches!(block, Block::Tuft | Block::Fern | Block::Bush) {
            biome.grass_tint()
        } else {
            [255; 3]
        };
        if grass {
            // Variation in shade is independent of the chosen texture.
            tint[0] = (u16::from(tint[0]) * (221 + (bits >> 9 & 31) as u16) / 255) as u8;
            tint[2] = (u16::from(tint[2]) * (195 + (bits >> 14 & 55) as u16) / 255) as u8;
        }
        let tip = match block {
            Block::Tuft | Block::Reed => 56,
            Block::Poppy | Block::Daisy | Block::Cornflower | Block::Heather | Block::Waterweed => {
                38
            }
            Block::Mushroom => 1,
            _ => 21,
        };
        let mut origin = p.as_vec3() + Vec3::new(0.5, 0., 0.5);
        let height = size.y;
        let tip = if short { 24 } else { tip };
        let width = size.x * std::f32::consts::SQRT_2;
        let flip = bits & 1 != 0;
        if distant {
            // Inside its cell, so floor() recovers the centre even at negative
            // coordinates and for translated copies of a wrapping world.
            self.card(
                Card {
                    origin,
                    side: Vec3::X * (width * 0.25),
                    height,
                    tile,
                    tint,
                    tip,
                    flags: BILLBOARD,
                    flip,
                },
                field_mesh,
            );
            return;
        }
        let angle = ((bits >> 13 & 1023) as f32 - 511.) * if grass { 0.0011 } else { 0.00027 };
        let (sin, cos) = (angle + std::f32::consts::FRAC_PI_4).sin_cos();
        let along = Vec3::new(cos, 0., sin);
        let across = Vec3::new(-sin, 0., cos);
        if grass {
            origin += Vec3::new(
                (bits >> 8 & 15) as f32 - 7.5,
                0.,
                (bits >> 4 & 15) as f32 - 7.5,
            ) * 0.015;
        }
        let first = Card {
            origin,
            side: along * (width * 0.49),
            height,
            tile,
            tint,
            tip,
            flags: 0,
            flip,
        };
        self.card(first, field_mesh);
        self.card(
            Card {
                side: across * (width * 0.49),
                flip: !flip,
                ..first
            },
            field_mesh,
        );
        if grass && !short {
            self.card(
                Card {
                    origin: origin + along * if flip { 0.19 } else { -0.19 },
                    side: across * (width * 0.36),
                    height: 0.20 + (bits >> 19 & 31) as f32 * 0.004,
                    tile: GRASSES[(bits as usize >> 6) & 1],
                    tip: 22,
                    flags: UNDERGROWTH,
                    ..first
                },
                field_mesh,
            );
        }
    }
}
