//! Baked poses share the avatar palette pipeline. The feet rest at y=0,
//! the muzzle faces +Z. One mesh per animal, including markings and hooves.
use super::*;
use crate::life::Species;

pub(crate) fn firefly() -> Mesh {
    let mut m = Model::default();
    m.add(0xffed56, [0., 0., -0.027], [0.051, 0.048, 0.065]);
    m.add(0x513b36, [0., 0., 0.023], [0.037, 0.038, 0.044]);
    for s in [-1., 1.] {
        m.add(0xafffe3, [s * 0.034, 0.019, 0.01], [0.047, 0.009, 0.033]);
    }
    m.mesh.unwrap()
}

fn fish(perch: bool, frame: usize) -> Mesh {
    let mut m = Model::default();
    let (back, side, fin) = if perch {
        (0x324831, 0xa9b54d, 0xf16c29)
    } else {
        (0x1d526e, 0x93d9ed, 0x4ea2c7)
    };
    let flick = (frame as f32 * std::f32::consts::FRAC_PI_4).sin();
    m.add(side, [0., 0.5, 0.], [0.14, 0.15, 0.42]);
    m.add(back, [0., 0.575, 0.], [0.125, 0.05, 0.41]);
    m.add(0xffedc5, [0., 0.432, 0.], [0.12, 0.033, 0.35]);
    m.add(side, [0., 0.51, 0.226], [0.11, 0.104, 0.071]);
    m.add(back, [0., 0.623, -0.04], [0.023, 0.065, 0.14]);
    m.add(side, [0.025 * flick, 0.5, -0.249], [0.074, 0.095, 0.13]);
    for s in [-1., 1.] {
        m.add(
            fin,
            [flick * 0.061, 0.5 + s * 0.045, -0.332],
            [0.04, 0.082, 0.082],
        );
        m.add(fin, [0.081 * s, 0.454, 0.07], [0.044, 0.034, 0.076]);
        m.add(0xffde81, [s * 0.072, 0.525, 0.16], [0.012, 0.055, 0.052]);
        m.add(0x101e29, [s * 0.078, 0.525, 0.164], [0.01, 0.033, 0.031]);
        if perch {
            for z in [-0.14, -0.05, 0.04] {
                m.add(back, [s * 0.07, 0.526, z], [0.012, 0.10, 0.037]);
            }
        }
    }
    m.mesh.unwrap()
}

pub(crate) fn animal(species: Species, frame: usize) -> Mesh {
    use Species::*;
    let mut m = Model::default();
    let (coat, dark, light) = match species {
        Perch | Herring => return fish(species == Perch, frame),
        Fox => (0xd35b22, 0x462b31, 0xffe6bc),
        Boar => (0x795044, 0x3e2d32, 0xc79172),
        Hare => (0xaf8060, 0x694736, 0xffeed2),
        Deer => (0xb26b37, 0x543225, 0xffe2b2),
        Chamois => (0x92704a, 0x382a29, 0xffe1ad),
    };
    let long_neck = matches!(species, Deer | Chamois);
    let body = species.body(frame == 8).expect("quadruped body");
    let (width, length, belly, depth, head) =
        (body.width, body.length, body.belly, body.depth, body.head);
    let swing = (frame as f32 * std::f32::consts::FRAC_PI_4).sin();
    let y = belly + depth * 0.5;
    let rear = -length * 0.5;
    m.add(coat, [0., y, 0.], [width, depth, length]);
    m.add(
        if species == Boar { dark } else { light },
        [0., belly + 0.02, 0.02],
        [width * 0.83, 0.07, length * 0.84],
    );
    // Shoulder ruff and hindquarters break up the silhouette in profile.
    if species == Boar {
        m.add(coat, [0., y + 0.07, 0.24], [0.61, 0.56, 0.38]);
        for i in 0..4 {
            m.add(
                dark,
                [0., y + 0.28 + i as f32 * 0.022, -0.05 + i as f32 * 0.09],
                [0.18, 0.12, 0.075],
            );
        }
    } else {
        m.add(
            light,
            [0., y - 0.045, length * 0.47],
            [width * 0.87, depth * 0.72, 0.13],
        );
        if species == Hare {
            m.add(coat, [0., y + 0.035, -0.135], [0.27, 0.25, 0.20]);
        }
    }
    for side in [-1., 1.] {
        if long_neck {
            m.add(
                dark,
                [side * width * 0.485, belly + 0.056, 0.],
                [0.024, 0.078, length * 0.88],
            );
            m.add(
                light,
                [side * width * 0.49, belly + 0.005, 0.],
                [0.018, 0.052, length * 0.7],
            );
        }
        if species == Fox {
            m.add(light, [side * 0.135, 0.32, 0.25], [0.063, 0.12, 0.19]);
        }
        for end in [-1., 1.] {
            let phase = if species == Hare { end } else { side * end } * swing;
            let x = width * 0.32 * side;
            let z = length * 0.34 * end;
            let size = width
                * if species == Hare && end < 0. {
                    0.40
                } else {
                    0.23
                };
            let lift = phase.max(0.) * belly * 0.21;
            let dz = phase * belly * 0.34;
            let joint = belly * 0.55;
            m.add(
                coat,
                [x, belly * 0.91, z + dz * 0.25],
                [size * 1.25, belly * 0.82, size * 1.42],
            );
            m.add(
                dark,
                [x, (joint + lift) * 0.5, z + dz * 0.72],
                [size * 0.82, joint - lift + 0.02, size],
            );
            m.add(
                0x302327,
                [x, lift + 0.025, z + dz * 0.72 + size * 0.15],
                [size, 0.05, size * 1.3],
            );
        }
    }
    match species {
        Fox => {
            for (i, c) in [coat, coat, light].into_iter().enumerate() {
                let t = i as f32;
                m.add(
                    c,
                    [
                        swing * t * 0.034,
                        y - 0.09 + t * 0.06,
                        rear - 0.09 - t * 0.17,
                    ],
                    [0.20, 0.21, 0.22],
                );
            }
        }
        Boar => {
            m.add(dark, [0., y + 0.26, 0.07], [0.32, 0.10, 0.62]);
            m.add(dark, [0., y + 0.05, rear - 0.04], [0.05, 0.19, 0.07]);
        }
        _ => m.add(
            light,
            [0., y + 0.04, rear],
            [width * 0.52, depth * 0.51, 0.13],
        ),
    }
    let face = body.face;
    let (hy, hz) = (face.y, face.z);
    let base = Vec3::new(0., y, length * 0.35);
    let axis = face - base;
    let joint = m
        .make_cube(
            coat,
            [0.; 3],
            [head * 0.76, head * 0.77, axis.length()],
            None,
        )
        .transformed_by(
            Transform::from_translation(base + axis * 0.5)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, axis.normalize())),
        );
    m.merge(joint);
    let mut detail = |c, x, y, z, w, h, d| {
        m.add(
            c,
            [x * head, hy + y * head, hz + z * head],
            [w * head, h * head, d * head],
        );
    };
    detail(coat, 0., 0., 0., 1., 0.88, 0.91);
    detail(light, 0., -0.19, 0.51, 0.64, 0.39, 0.43);
    detail(dark, 0., -0.295, 0.73, 0.30, 0.035, 0.02);
    if species == Fox {
        detail(light, 0., -0.28, 0.18, 1.08, 0.27, 0.63);
    }
    detail(
        if species == Boar { 0xbf8073 } else { 0x30242c },
        0.,
        -0.13,
        0.75,
        if species == Boar { 0.58 } else { 0.28 },
        0.22,
        0.14,
    );
    for s in [-1., 1.] {
        if long_neck || species == Fox {
            detail(light, s * 0.32, 0.245, 0.47, 0.18, 0.073, 0.045);
        }
        if species == Boar {
            detail(dark, s * 0.38, 0.22, 0.48, 0.27, 0.09, 0.08);
        }
        if species == Chamois {
            detail(light, s * 0.31, 0.12, 0.46, 0.26, 0.55, 0.04);
            detail(dark, s * 0.25, 0.75, -0.05, 0.13, 0.76, 0.15);
            detail(dark, s * 0.25, 1.10, -0.18, 0.13, 0.15, 0.29);
        }
        if species == Boar {
            detail(0xffebc6, s * 0.37, -0.09, 0.67, 0.13, 0.36, 0.16);
            detail(dark, s * 0.14, -0.13, 0.83, 0.10, 0.11, 0.03);
        }
        let ear = match species {
            Hare => 1.24,
            Fox => 0.53,
            _ => 0.36,
        };
        let ex = if long_neck { 0.52 } else { 0.33 };
        detail(dark, s * ex, 0.34 + ear * 0.5, -0.13, 0.27, ear, 0.23);
        if matches!(species, Fox | Hare) {
            detail(dark, s * ex, 0.38 + ear, -0.13, 0.15, 0.12, 0.17);
        }
        detail(
            if species == Hare { 0xe5a38c } else { coat },
            s * ex,
            0.32 + ear * 0.5,
            0.,
            0.16,
            ear * 0.73,
            0.05,
        );
        detail(0x201c2b, s * 0.34, 0.08, 0.47, 0.16, 0.19, 0.09);
        detail(0xfff8d8, s * 0.36, 0.13, 0.52, 0.05, 0.06, 0.02);
    }
    m.mesh.unwrap()
}
