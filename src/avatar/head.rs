//! Head geometry in model units. Half a unit is one texel at 32 px per block.
use super::{GOLD, INK, Look, Race::*, Sex};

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

fn mix(a: u32, b: u32, weight: u32) -> u32 {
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

    pub(crate) fn head(
        &self,
        helmet: Option<(u32, u32)>,
        mut add: impl FnMut(u32, [f32; 3], [f32; 3]),
    ) {
        let palettes = self.palettes();
        let [skin, hair, eye, cloth] = std::array::from_fn(|i| palettes[i].1[self.colors[i]]);
        let [style, eyes, mouth, detail] = self.styles;
        let dark = mix(hair, 0x100e22, 38);
        let light = mix(hair, 0xffdbac, 24);
        let shade = mix(skin, 0x391631, 24);
        let blush = mix(skin, 0xe56458, 34);
        let long = style == 2 || style == 5 || (style == 0 && self.sex == Sex::Female);
        let beard = self.race == Dwarf && self.sex == Sex::Male;
        add(skin, [0., 0., 0.], [8., 8., 7.]);
        add(shade, [0., -3.74, 3.51], [7.98, 0.5, 0.06]);
        let back = if long {
            10.
        } else if style == 6 {
            4.
        } else {
            7.
        };
        add(dark, [0., 4. - back / 2., -3.5], [8.2, back, 1.]);
        for i in 0..5 {
            let len = back - 0.5 * (i % 3) as f32;
            add(
                if i % 2 == 0 { hair } else { dark },
                [(i as f32 - 2.) * 1.6, 4. - len / 2., -4.],
                [1.58, len, 0.35],
            );
        }
        if let Some((cap, trim)) = helmet {
            add(cap, [0., 3.45, 0.], [8.65, 2.3, 7.8]);
            add(trim, [0., 2.35, 0.], [8.9, 0.7, 8.]);
            add(GOLD, [0., 2., 4.], [1., 1.7, 0.5]);
        } else {
            let crown = if style == 6 { 0.5 } else { 1.5 };
            add(hair, [0., 3.5, 0.], [8.5, crown + 0.5, 7.65]);
            // The fringe is made of overlapping locks, with alternating depth and tips.
            let tips = match style {
                1 => [0.5, 1.5, 2., 2.5, 3., 3.5, 2.5, 1.5],
                2 => [1., 2., 2.5, 3., 3., 2.5, 2., 1.],
                3 => [3., 3., 2.5, 1.5, 1.5, 2.5, 3., 3.],
                4 => [1., 2., 2.5, 2.5, 3., 3., 2.5, 1.],
                5 => [1., 1.5, 2.5, 2., 1.5, 2.5, 1.5, 1.],
                6 => [3., 3., 3.5, 3.5, 3.5, 3.5, 3., 3.],
                _ => [1., 2., 1.5, 2., 1., 2.5, 2., 1.5],
            };
            for (i, bottom) in tips.into_iter().enumerate() {
                let x = i as f32 - 3.5;
                let top = match style {
                    1 => 5.5 - (x - 1.).abs() * 0.32,
                    3 if x.abs() < 1. => 5.75,
                    5 => {
                        if i % 2 == 0 {
                            5.
                        } else {
                            4.5
                        }
                    }
                    6 => 4.,
                    _ => 4.5 + 0.5 * (i % 2) as f32,
                };
                let z = if i % 2 == 0 { 3.75 } else { 3.9 };
                add(
                    if i % 3 == 0 { dark } else { hair },
                    [x, (bottom + top) / 2., z],
                    [1., top - bottom, 0.7],
                );
                if style != 6 {
                    add(light, [x, top - 0.75, z + 0.36], [0.94, 0.5, 0.08]);
                }
            }
            if style == 3 {
                add(hair, [0., 4.95, -0.25], [2.25, 1.8, 7.7]);
                add(light, [0., 5.87, -0.25], [1.2, 0.18, 7.5]);
            } else if style == 4 {
                add(dark, [0., 4.65, -2.25], [4., 2.6, 3.7]);
                add(hair, [0., 5.3, -2.2], [3.3, 1.7, 3.9]);
                add(GOLD, [0., 4.6, -2.2], [4.12, 0.45, 4.]);
            }
        }

        for s in [-1., 1.] {
            let side = helmet.map_or(hair, |h| h.0);
            let len = if style == 6 && helmet.is_none() {
                2.
            } else {
                4.5
            };
            add(side, [s * 4., 3.8 - len / 2., 0.], [0.8, len, 7.3]);
            if long && helmet.is_none() {
                for j in 0..4 {
                    let offset = if j % 2 == 0 { 0.25 } else { 0. };
                    let x = s * (3.92 + offset);
                    let y = 0.8 - j as f32 * 1.8;
                    add(
                        if j % 2 == 0 { hair } else { dark },
                        [x, y, 3.58],
                        [1.22, 1.9, 1. + offset],
                    );
                    if style == 2 {
                        add(light, [x, y + 0.15, 4.25], [0.7, 0.55, 0.25]);
                    }
                }
                if style == 2 {
                    add(GOLD, [s * 3.92, -5.1, 3.58], [1.32, 0.55, 1.25]);
                    add(hair, [s * 3.92, -5.7, 3.58], [0.92, 0.72, 0.95]);
                }
            }
            match self.race {
                Elf | Dusk | HalfElf | HalfDusk => {
                    let count = if matches!(self.race, Elf | Dusk) {
                        4
                    } else {
                        2
                    };
                    for i in 0..count {
                        let t = i as f32;
                        add(
                            skin,
                            [s * (4.4 + t * 0.85), t * 0.8, 0.],
                            [1., 3. - 0.6 * t, 1.5],
                        );
                        add(
                            blush,
                            [s * (4.4 + t * 0.85), t * 0.8, 0.76],
                            [0.65, 1. - 0.2 * t, 0.1],
                        );
                    }
                    add(GOLD, [s * 4.8, -1., 0.8], [0.5, 1.25, 0.5]);
                }
                _ => {
                    add(shade, [s * 4.18, -0.84, 0.], [1.2, 1.9, 1.4]);
                    if self.race == Dwarf && !beard {
                        add(GOLD, [s * 4.45, -1.9, 0.55], [0.65, 1.2, 0.7]);
                    }
                }
            }
            // Stacked eyelid, iris, pupil and catchlight.
            let height = [1.45, 1.9, 1.05, 1.3][eyes];
            let tilt = [0., 0.12, 0.46, -0.32][eyes];
            let y = -0.52;
            add(dark, [s * 1.55, 0.93 - tilt / 2., 3.56], [1.25, 0.36, 0.15]);
            add(dark, [s * 2.52, 0.93 + tilt / 2., 3.56], [0.76, 0.36, 0.15]);
            add(0xfff8ec, [s * 2., y, 3.56], [2.08, height, 0.14]);
            add(eye, [s * 1.83, y, 3.64], [1.24, height, 0.12]);
            add(INK, [s * 1.76, y + 0.18, 3.72], [0.64, height * 0.67, 0.1]);
            add(INK, [s * 2., y + height / 2., 3.78], [2.2, 0.3, 0.1]);
            add(
                INK,
                [s * 3.02, y + height / 2. + tilt, 3.79],
                [0.46, 0.36, 0.12],
            );
            add(0xffffff, [s * 1.52, y + 0.25, 3.86], [0.43, 0.44, 0.12]);
            add(blush, [s * 2.64, -1.73, 3.53], [1.38, 0.42, 0.09]);
            if detail == 1 || (detail == 0 && self.race == Halfling) {
                for j in 0..3 {
                    add(
                        shade,
                        [
                            s * (1.9 + j as f32 * 0.55),
                            -1.84 - (j % 2) as f32 * 0.38,
                            3.6,
                        ],
                        [0.31, 0.32, 0.1],
                    );
                }
            }
            if detail == 3 || (detail == 0 && matches!(self.race, Dusk | HalfDusk)) {
                for j in 0..2 {
                    add(
                        if detail == 3 { cloth } else { eye },
                        [s * (2.4 + j as f32 * 0.65), -2. - j as f32 * 0.28, 3.61],
                        [0.42, 1.2, 0.14],
                    );
                }
            }
            if detail == 4 {
                for sign in [-1., 1.] {
                    add(INK, [s * 2., y + sign * 1.14, 4.], [2.85, 0.25, 0.22]);
                    add(INK, [s * 2. + sign * 1.3, y, 4.], [0.25, 2.28, 0.22]);
                }
                add(GOLD, [s * 3.28, y + 0.75, 4.13], [0.32, 0.36, 0.1]);
            }
            if beard {
                add(hair, [s * 3., -3., 3.6], [2., 3.4, 1.]);
            }
        }
        if detail == 4 {
            add(GOLD, [0., -0.24, 4.], [1.3, 0.28, 0.2]);
        }
        if detail == 2 {
            for j in 0..5 {
                add(
                    mix(skin, 0x8e3545, 62),
                    [2.62 - j as f32 * 0.26, 1.5 - j as f32 * 0.9, 3.89],
                    [0.32, 0.94, 0.12],
                );
            }
        }
        if beard {
            add(hair, [0., -4.1, 3.9], [5., 3.7, 1.5]);
            add(GOLD, [0., -5.55, 4.], [3.5, 0.68, 1.8]);
            add(dark, [0., -6.25, 4.], [3., 0.85, 1.5]);
        }
        add(shade, [0., -1.65, 3.62], [0.82, 0.36, 0.32]);
        let lip = mix(skin, 0x4a1427, 78);
        let z = if beard { 4.7 } else { 3.6 };
        add(lip, [0., -2.7, z], [1.8, 0.43, 0.2]);
        if mouth == 2 {
            add(lip, [0., -2.65, z], [2.5, 0.9, 0.24]);
            add(0xfff6e5, [0., -2.48, z + 0.14], [2., 0.4, 0.11]);
        } else {
            add(blush, [0., -3., z], [1.2, 0.22, 0.12]);
            if mouth != 1 {
                add(lip, [0.98, -2.45, z], [0.43, 0.4, 0.22]);
                if mouth == 0 {
                    add(lip, [-0.98, -2.45, z], [0.43, 0.4, 0.22]);
                }
            }
        }
    }
}
