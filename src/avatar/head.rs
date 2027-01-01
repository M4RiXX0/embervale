//! Head geometry in model units. The same textured cuboids drive the HUD and 3D portrait.
use super::{EDGE, GOLD, Layer, Look, Race::*, Sex, Surface};

/// Append new variants to keep saved style indices stable.
pub const FEATURES: [(&str, &[&str]); 4] = [
    (
        "style.hair",
        &[
            "style.classic",
            "style.sweep",
            "style.braids",
            "style.crest",
            "style.bun",
            "style.waves",
            "style.crop",
        ],
    ),
    (
        "style.eyes",
        &["style.almond", "style.round", "style.sharp", "style.soft"],
    ),
    (
        "style.mouth",
        &["style.smile", "style.neutral", "style.grin", "style.smirk"],
    ),
    (
        "style.detail",
        &[
            "style.natural",
            "style.freckles",
            "style.scar",
            "style.paint",
            "style.glasses",
        ],
    ),
];

pub(super) fn mix(a: u32, b: u32, weight: u32) -> u32 {
    [0, 8, 16]
        .into_iter()
        .map(|shift| {
            let channel = |rgb: u32| (rgb >> shift) & 255u32;
            ((channel(a) * (100 - weight) + channel(b) * weight) / 100) << shift
        })
        .sum()
}

impl Look {
    pub fn cycle(&mut self, i: usize, step: i32) {
        self.styles[i] =
            (self.styles[i] as i32 + step).rem_euclid(FEATURES[i].1.len() as i32) as usize;
    }

    pub(crate) fn helmet(&self, gear: crate::game::Gear) -> Option<(Layer, u32, u32)> {
        if let Some(layer) = gear.outer[0] {
            return Some((
                layer,
                super::armor_color(layer),
                if layer == Layer::Leather {
                    super::FLEECE
                } else {
                    EDGE
                },
            ));
        }
        let cloth = self.palettes()[3].1[self.colors[3]];
        gear.clothes[0].then_some((Layer::Cloth, cloth, cloth))
    }

    pub(crate) fn head(
        &self,
        helmet: Option<(Layer, u32, u32)>,
        mut add: impl FnMut(Surface, u32, [f32; 3], [f32; 3]),
    ) {
        let palettes = self.palettes();
        let [skin, hair, _, _] = std::array::from_fn(|i| palettes[i].1[self.colors[i]]);
        let [style, ..] = self.styles;
        let dark = mix(hair, 0x100e22, 38);
        let light = mix(hair, 0xffdbac, 24);
        let shade = mix(skin, 0x391631, 24);

        let long = style == 2 || style == 5 || (style == 0 && self.sex == Sex::Female);
        let beard = self.race == Dwarf && self.sex == Sex::Male;
        add(Surface::Face, skin, [0., 0., 0.], [8., 8., 7.]);
        add(Surface::Skin, shade, [0., -3.75, 3.5], [8., 0.5, 0.25]);
        let back = if long {
            10.
        } else if style == 6 {
            4.
        } else {
            7.
        };
        add(
            Surface::Hair,
            dark,
            [0., 4. - back / 2., -3.5],
            [8.2, back, 1.],
        );
        for i in 0..5 {
            let len = back - 0.5 * (i % 3) as f32;
            add(
                Surface::Hair,
                if i % 2 == 0 { hair } else { dark },
                [(i as f32 - 2.) * 1.6, 4. - len / 2., -4.],
                [1.58, len, 0.35],
            );
        }
        if let Some((layer, cap, trim)) = helmet {
            add(
                Surface::Gear(layer, 0),
                cap,
                [0., 3.45, 0.],
                [8.65, 2.3, 7.8],
            );
            add(Surface::Detail, trim, [0., 2.35, 0.], [8.9, 0.7, 8.]);
            if layer == Layer::Leather {
                add(
                    Surface::Gear(layer, 0),
                    cap,
                    [0., 0., -4.1],
                    [8.95, 6.8, 1.25],
                );
                for side in [-1., 1.] {
                    add(
                        Surface::Gear(layer, 0),
                        cap,
                        [side * 4.21, -0.56, -0.84],
                        [0.83, 6.8, 6.99],
                    );
                    add(
                        Surface::Detail,
                        trim,
                        [side * 4.21, 0.25, 3.0],
                        [0.82, 4.1, 1.31],
                    );
                }
            } else {
                add(Surface::Detail, GOLD, [0., 2., 4.], [1., 1.7, 0.5]);
            }
        } else {
            let crown = if style == 6 { 0.5 } else { 1.5 };
            add(Surface::Hair, hair, [0., 3.5, 0.], [8.5, crown + 0.5, 7.65]);
            // Stagger the depth of neighbouring locks, keeping the hairline
            // and highlights on the same pixel grid as the eyes.
            let cropped = style == 6;
            let peak = if cropped { 4.5 } else { 5.25 };
            let rows = if cropped { 14 } else { 21 };
            for (u, start, end) in super::surface::profile(&format!("fringe_{style}"), 32, rows) {
                let x = u - 4.;
                let lock = u as usize;
                let z = if lock.is_multiple_of(2) { 3.75 } else { 4. };
                let top = peak - start;
                let bottom = peak - end;
                let strand = if lock.is_multiple_of(3) {
                    mix(hair, dark, 55)
                } else {
                    hair
                };
                add(
                    Surface::Hair,
                    strand,
                    [x, (bottom + top) * 0.5, z],
                    [0.25, top - bottom, 1.],
                );
                if !cropped && top - bottom >= 1.5 && !((u * 4.) as usize).is_multiple_of(4) {
                    add(
                        Surface::Hair,
                        light,
                        [x, top - 0.875, z + 0.5],
                        [0.25, 0.25, 0.25],
                    );
                }
            }
            if style == 3 {
                add(Surface::Hair, hair, [0., 4.95, -0.25], [2.25, 1.8, 7.7]);
                add(Surface::Hair, light, [0., 5.87, -0.25], [1.2, 0.18, 7.5]);
            } else if style == 4 {
                add(Surface::Hair, dark, [0., 4.65, -2.25], [4., 2.6, 3.7]);
                add(Surface::Hair, hair, [0., 5.3, -2.2], [3.3, 1.7, 3.9]);
                add(Surface::Detail, GOLD, [0., 4.6, -2.2], [4.12, 0.45, 4.]);
            }
        }

        for s in [-1., 1.] {
            let side = helmet.map_or(hair, |h| h.1);
            let len = if style == 6 && helmet.is_none() {
                2.
            } else {
                4.5
            };
            add(
                helmet.map_or(Surface::Hair, |h| Surface::Gear(h.0, 0)),
                side,
                [s * 4., 3.8 - len / 2., 0.],
                [0.8, len, 7.3],
            );
            if long && helmet.is_none() {
                for j in 0..4 {
                    let offset = if j % 2 == 0 { 0.25 } else { 0. };
                    let x = s * (3.92 + offset);
                    let y = 0.8 - j as f32 * 1.8;
                    add(
                        Surface::Hair,
                        if j % 2 == 0 { hair } else { dark },
                        [x, y, 3.58],
                        [1.22, 1.9, 1. + offset],
                    );
                    if style == 2 {
                        add(Surface::Hair, light, [x, y + 0.15, 4.25], [0.7, 0.55, 0.25]);
                    }
                }
                if style == 2 {
                    add(
                        Surface::Detail,
                        GOLD,
                        [s * 3.92, -5.1, 3.58],
                        [1.32, 0.55, 1.25],
                    );
                    add(
                        Surface::Hair,
                        hair,
                        [s * 3.92, -5.7, 3.58],
                        [0.92, 0.72, 0.95],
                    );
                }
            }
            let (mask, width, height, peak) = match self.race {
                Elf | Dusk => ("ear_elf", 14, 17, 2.75),
                HalfElf | HalfDusk => ("ear_elf", 9, 13, 1.75),
                _ => ("ear", 5, 8, 0.25),
            };
            for (u, start, end) in super::surface::profile(mask, width, height) {
                let x = s * (3.75 + u);
                let y = peak - (start + end) * 0.5;
                add(Surface::Skin, skin, [x, y, 0.], [0.25, end - start, 1.25]);
                if end - start >= 1. && u > 0.5 {
                    add(
                        Surface::Skin,
                        mix(skin, 0xa54849, 35),
                        [x, y, 0.625],
                        [0.25, end - start - 0.75, 0.25],
                    );
                }
            }
            if matches!(self.race, Elf | Dusk | HalfElf | HalfDusk) {
                add(Surface::Detail, GOLD, [s * 4.8, -1., 0.8], [0.5, 1.25, 0.5]);
            } else if self.race == Dwarf && !beard {
                add(
                    Surface::Detail,
                    GOLD,
                    [s * 4.45, -1.9, 0.55],
                    [0.65, 1.2, 0.7],
                );
            }
            if beard {
                add(Surface::Hair, hair, [s * 3.3, -3., 3.48], [1.35, 3.4, 1.]);
            }
        }
        if beard {
            add(Surface::Hair, hair, [0., -4.7, 3.9], [5.4, 2.4, 1.5]);
            add(Surface::Detail, GOLD, [0., -5.55, 4.], [3.5, 0.68, 1.8]);
            add(Surface::Hair, dark, [0., -6.25, 4.], [3., 0.85, 1.5]);
        }
    }
}
