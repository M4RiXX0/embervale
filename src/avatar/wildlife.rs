//! Baked poses share the avatar palette pipeline. The feet rest at y=0,
//! the muzzle faces +Z. One mesh per animal, including markings and hooves.
use super::*;
use crate::life::{Pose, Species};
mod paint;
mod predators;
use paint::{Paint, Painted};

pub(crate) fn firefly() -> Mesh {
    let mut m = Painted::default();
    m.add(Paint::Glow, [0., 0., -0.027], [0.051, 0.048, 0.065]);
    m.add(Paint::Shell, [0., 0., 0.023], [0.037, 0.038, 0.044]);
    for s in [-1., 1.] {
        m.add(Paint::Wing, [s * 0.034, 0.019, 0.01], [0.047, 0.009, 0.033]);
    }
    m.finish()
}

fn fish(perch: bool, frame: Pose) -> Mesh {
    let mut m = Painted::default();
    let (back, side, fin) = if perch {
        (Paint::PerchBack, Paint::Coat, Paint::Fin)
    } else {
        (Paint::SeaBack, Paint::Coat, Paint::SeaFin)
    };
    let flick = frame.phase().sin();
    m.add(side, [0., 0.5, 0.], [0.14, 0.15, 0.42]);
    m.add(back, [0., 0.575, 0.], [0.125, 0.05, 0.41]);
    m.add(Paint::Belly, [0., 0.432, 0.], [0.12, 0.033, 0.35]);
    m.add(side, [0., 0.51, 0.226], [0.11, 0.104, 0.071]);
    // Stepped dorsal rays, lateral line and two lobes of the caudal fin.
    for (i, h) in [0.03, 0.06, 0.08, 0.09, 0.05].into_iter().enumerate() {
        let h = if perch { h } else { h * 0.55 };
        m.add(
            back,
            [0., 0.59 + h * 0.5, -0.13 + i as f32 * 0.03125],
            [0.02, h, 0.034],
        );
    }
    m.add(Paint::Gill, [0., 0.479, 0.264], [0.086, 0.016, 0.016]);
    m.add(side, [0.025 * flick, 0.5, -0.249], [0.074, 0.095, 0.13]);
    for s in [-1., 1.] {
        m.add(
            fin,
            [flick * 0.061, 0.5 + s * 0.045, -0.332],
            [0.04, 0.082, 0.082],
        );
        m.add(fin, [0.081 * s, 0.454, 0.07], [0.044, 0.034, 0.076]);
        m.add(
            Paint::EyeRing,
            [s * 0.072, 0.525, 0.16],
            [0.012, 0.055, 0.052],
        );
        m.add(
            Paint::FishEye,
            [s * 0.078, 0.525, 0.164],
            [0.01, 0.033, 0.031],
        );
        m.add(
            Paint::Stripe,
            [s * 0.071, 0.474, -0.044],
            [0.014, 0.016, 0.30],
        );
        m.add(back, [s * 0.072, 0.511, 0.103], [0.016, 0.092, 0.019]);
        // Flared gill covers with a narrow reflective edge.
        m.add(side, [s * 0.075, 0.506, 0.112], [0.023, 0.115, 0.072]);
        m.add(
            Paint::Stripe,
            [s * 0.086, 0.502, 0.095],
            [0.015, 0.082, 0.015],
        );
        m.add(Paint::Shine, [s * 0.087, 0.538, 0.17], [0.01, 0.014, 0.014]);
        m.add(
            fin,
            [flick * 0.074, 0.5 + s * 0.085, -0.38],
            [0.026, 0.049, 0.056],
        );
        if perch {
            for z in [-0.14, -0.05, 0.04] {
                m.add(back, [s * 0.07, 0.526, z], [0.012, 0.10, 0.037]);
            }
        }
    }
    m.finish()
}

fn pheasant(frame: Pose) -> Mesh {
    let mut m = Painted::default();
    let body = Species::Pheasant.body(frame).unwrap();
    let phase = frame.phase();
    let spread = if matches!(frame, Pose::Flutter(_)) {
        0.5 - 0.5 * phase.cos()
    } else {
        0.
    };
    let chest = body.belly + body.depth * 0.5;
    let neck = Vec3::new(0., chest, 0.12);
    let face = body.face;
    let green = Paint::Emerald;
    let copper = Paint::Coat;
    let gold = Paint::Gold;
    let ink = Paint::Ink;
    m.add(
        copper,
        [0., chest, 0.],
        [body.width, body.depth * 0.8, body.length],
    );
    m.add(Paint::Chest, [0., chest, -0.01], [0.2, body.depth, 0.32]);
    m.add(Paint::Breast, [0., chest, 0.17], [0.19, 0.17, 0.11]);
    // The white collar follows the neck down when the bird pecks.
    for (i, c) in [copper, Paint::Collar, green, green]
        .into_iter()
        .enumerate()
    {
        let p = neck.lerp(face, (i as f32 + 0.5) * 0.25);
        m.add(c, p.to_array(), [0.128, 0.095, 0.13]);
    }
    m.add(green, face.to_array(), [body.head, 0.16, 0.18]);
    m.add(
        Paint::Beak,
        [0., face.y - 0.024, face.z + 0.11],
        [0.085, 0.055, 0.08],
    );
    m.add(
        Paint::Tip,
        [0., face.y - 0.034, face.z + 0.158],
        [0.05, 0.031, 0.045],
    );
    for s in [-1., 1.] {
        m.add(
            Paint::Wattle,
            [s * 0.082, face.y, face.z + 0.018],
            [0.035, 0.092, 0.132],
        );
        m.add(
            Paint::Wattle,
            [s * 0.060, face.y, face.z + 0.09],
            [0.066, 0.09, 0.02],
        );
        m.add(
            ink,
            [s * 0.088, face.y + 0.013, face.z + 0.067],
            [0.04, 0.051, 0.049],
        );
        m.add(
            Paint::Iris,
            [s * 0.105, face.y + 0.026, face.z + 0.084],
            [0.015, 0.015, 0.015],
        );
        m.add(
            Paint::Pupil,
            [s * 0.063, face.y + 0.079, face.z - 0.06],
            [0.038, 0.072, 0.073],
        );
        let step = s * phase.sin();
        let lift = 0.065 * step.max(0.);
        m.add(
            Paint::Leg,
            [s * 0.065, 0.12 + lift * 0.5, step * 0.032],
            [0.03, 0.20 - lift, 0.034],
        );
        m.add(
            gold,
            [s * 0.065, 0.016 + lift, 0.026 + step * 0.045],
            [0.061, 0.031, 0.126],
        );
        let joint = Vec3::new(s * 0.115, chest + 0.07, 0.063);
        let turn = Quat::from_rotation_z(s * spread * 1.98);
        for (i, c) in [gold, Paint::Amber, Paint::Rust, Paint::Umber, ink]
            .into_iter()
            .enumerate()
        {
            let t = i as f32;
            let feather = m.make_cube(
                c,
                [s * 0.025, -0.025 - t * 0.039, -0.072 - t * 0.029],
                [0.056, 0.057, 0.26 - t * 0.016],
            );
            m.merge(feather.transformed_by(Transform::from_translation(joint).with_rotation(turn)));
        }
    }
    for i in 0..10 {
        let t = i as f32;
        m.add(
            if i % 3 == 1 { ink } else { Paint::Quill },
            [0., chest + 0.066 + t * 0.013, -0.17 - t * 0.046],
            [0.128 - t * 0.009, 0.047, 0.055],
        );
    }
    m.finish()
}

pub(crate) fn animal(species: Species, frame: Pose) -> Mesh {
    use Species::*;
    let mut m = Painted::default();
    let (coat, dark, light) = match species {
        Wolf | Bear => return predators::model(species, frame),
        Pheasant => return pheasant(frame),
        Perch | Herring => return fish(species == Perch, frame),
        Fox => (Paint::Coat, Paint::DarkFox, Paint::Cream),
        Boar => (Paint::Coat, Paint::DarkBoar, Paint::Bristle),
        Hare => (Paint::Coat, Paint::DarkHare, Paint::White),
        Deer => (Paint::Coat, Paint::DarkDeer, Paint::Pale),
        Chamois => (Paint::Coat, Paint::DarkChamois, Paint::Buff),
    };
    let long_neck = matches!(species, Deer | Chamois);
    let body = species.body(frame).expect("quadruped body");
    let (width, length, belly, depth, head) =
        (body.width, body.length, body.belly, body.depth, body.head);
    let swing = frame.phase().sin();
    let y = belly + depth * 0.5;
    let rear = -length * 0.5;
    // Inset the upper and lower edges to round the ribcage in cross section.
    m.add(coat, [0., y, 0.], [width, depth * 0.78, length]);
    m.add(coat, [0., y, 0.], [width * 0.86, depth, length * 0.94]);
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
        if species == Deer {
            for (i, z) in [-0.35, -0.24, -0.13, -0.02, 0.09].into_iter().enumerate() {
                let rise = if i % 2 == 0 { 0.09 } else { 0.045 };
                m.add(
                    light,
                    [side * width * 0.5, y + rise, z],
                    [0.016, 0.032, 0.048],
                );
                m.add(
                    Paint::Spot,
                    [side * width * 0.5, y + rise - 0.09, z + 0.03],
                    [0.016, 0.033, 0.03],
                );
            }
        }
        if species == Boar {
            for i in 0..5 {
                let z = i as f32 * 0.08 - 0.38;
                m.add(
                    Paint::Mane,
                    [side * 0.277, y + 0.15 - (i % 3) as f32 * 0.03, z],
                    [0.02, 0.085, 0.03],
                );
            }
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
            let lift = if species == Hare {
                phase.max(0.) * belly * 0.21
            } else if matches!(frame, Pose::Graze(_)) {
                0.
            } else {
                (side * end * frame.phase().cos()).max(0.) * belly * 0.21
            };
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
            let foot_z = z + dz * 0.72 + size * 0.15;
            if long_neck || species == Boar {
                for toe in [-1., 1.] {
                    m.add(
                        Paint::Hoof,
                        [x + toe * size * 0.27, lift + 0.03125, foot_z],
                        [size * 0.46, 0.0625, size * 1.35],
                    );
                }
            } else {
                let paw = if species == Hare { light } else { dark };
                m.add(
                    paw,
                    [x, lift + 0.0234375, foot_z],
                    [size, 0.046875, size * 1.5],
                );
            }
        }
    }
    match species {
        Fox => {
            for (i, width) in [0.13, 0.18, 0.22, 0.23, 0.21, 0.16, 0.09]
                .into_iter()
                .enumerate()
            {
                let t = i as f32;
                let x = swing * t * 0.018;
                let h = y - 0.09 + (t - 1.5).powi(2) * 0.012;
                let z = rear - 0.028 - t * 0.08;
                m.add(
                    if i < 5 { coat } else { light },
                    [x, h, z],
                    [width, width, 0.112],
                );
                if i < 5 {
                    m.add(
                        Paint::Brush,
                        [x, h - width * 0.44, z],
                        [width * 0.76, 0.048, 0.10],
                    );
                }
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
    if species == Boar {
        // A solid, tapering ruff overlaps the skull throughout the rooting cycle.
        let tuck = frame.bend();
        m.add(
            coat,
            [0., y + 0.025 - 0.075 * tuck, 0.43],
            [0.50, 0.48, 0.22],
        );
        m.add(
            dark,
            [0., y + 0.23 - 0.075 * tuck, 0.42],
            [0.26, 0.12, 0.18],
        );
    } else {
        let base = body.shoulder;
        let axis = face - base;
        let joint = m
            .make_cube(coat, [0.; 3], [head * 0.76, head * 0.77, axis.length()])
            .transformed_by(
                Transform::from_translation(base + axis * 0.5)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Z, axis.normalize())),
            );
        m.merge(joint);
    }
    let mut detail = |c, x, y, z, w, h, d| {
        m.add(
            c,
            [x * head, hy + y * head, hz + z * head],
            [w * head, h * head, d * head],
        );
    };
    detail(coat, 0., 0., 0., 1., 0.88, 0.91);
    let snout = if species == Boar {
        frame.bend() * 0.17
    } else {
        0.
    };
    detail(light, 0., -0.19 - snout, 0.51, 0.64, 0.39, 0.43);
    detail(dark, 0., -0.295 - snout, 0.73, 0.30, 0.035, 0.02);
    if species == Fox {
        detail(light, 0., -0.28, 0.18, 1.08, 0.27, 0.63);
    }
    detail(
        if species == Boar {
            Paint::Snout
        } else {
            Paint::Nose
        },
        0.,
        -0.13 - snout,
        0.75,
        if species == Boar { 0.58 } else { 0.28 },
        0.22,
        0.14,
    );
    if species == Hare {
        detail(Paint::Pink, 0., -0.10, 0.82, 0.20, 0.12, 0.08);
    }
    for s in [-1., 1.] {
        if long_neck || species == Fox {
            detail(light, s * 0.32, 0.245, 0.47, 0.18, 0.073, 0.045);
        }
        if species == Boar {
            detail(dark, s * 0.38, 0.22, 0.48, 0.27, 0.09, 0.08);
        }
        if species == Fox {
            for i in 0..3 {
                detail(
                    light,
                    s * (0.47 + i as f32 * 0.055),
                    -0.09 - i as f32 * 0.078,
                    0.28,
                    0.21,
                    0.11,
                    0.30,
                );
            }
            detail(dark, s * 0.205, -0.06, 0.55, 0.075, 0.16, 0.055);
        }
        if species == Deer {
            // Branched beams sit behind the ears, clear of the muzzle while grazing.
            for (i, (x, y, z)) in [
                (0.23, 0.54, -0.20),
                (0.34, 0.72, -0.27),
                (0.48, 0.88, -0.35),
                (0.62, 1.04, -0.43),
                (0.71, 1.23, -0.47),
            ]
            .into_iter()
            .enumerate()
            {
                let bone = if i < 3 { Paint::Antler } else { Paint::Beam };
                detail(bone, s * x, y, z, 0.17, 0.26, 0.15);
                if i == 1 || i == 3 {
                    detail(Paint::Branch, s * x, y + 0.15, z + 0.08, 0.10, 0.32, 0.10);
                    detail(Paint::Point, s * x, y + 0.31, z + 0.15, 0.075, 0.14, 0.09);
                }
            }
        }
        if species == Hare {
            detail(light, s * 0.22, -0.18, 0.58, 0.35, 0.30, 0.29);
            for offset in [-0.08, 0.08] {
                detail(
                    Paint::Coat,
                    s * 0.47,
                    -0.17 + offset,
                    0.60,
                    0.40,
                    0.06,
                    0.06,
                );
            }
        }
        if species == Chamois {
            detail(dark, s * 0.24, 1.02, -0.32, 0.11, 0.21, 0.12);
            detail(light, s * 0.31, 0.12, 0.46, 0.26, 0.55, 0.04);
            detail(dark, s * 0.25, 0.75, -0.05, 0.13, 0.76, 0.15);
            detail(dark, s * 0.25, 1.10, -0.18, 0.13, 0.15, 0.29);
        }
        if species == Boar {
            detail(
                Paint::Ivory,
                s * 0.36,
                -0.21 - snout,
                0.64,
                0.18,
                0.16,
                0.19,
            );
            detail(Paint::Tusk, s * 0.42, -0.09 - snout, 0.70, 0.12, 0.21, 0.13);
            detail(Paint::Edge, s * 0.46, 0.045 - snout, 0.75, 0.07, 0.16, 0.08);
            detail(dark, s * 0.14, -0.13 - snout, 0.83, 0.10, 0.11, 0.03);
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
            if species == Hare { Paint::Ear } else { coat },
            s * ex,
            0.32 + ear * 0.5,
            0.,
            0.16,
            ear * 0.73,
            0.05,
        );
        let iris = if species == Fox {
            Paint::Orange
        } else {
            Paint::Brown
        };
        detail(iris, s * 0.34, 0.027, 0.494, 0.18, 0.14, 0.075);
        detail(Paint::Black, s * 0.34, 0.08, 0.47, 0.16, 0.19, 0.09);
        detail(Paint::Glint, s * 0.36, 0.13, 0.52, 0.05, 0.06, 0.02);
    }
    m.finish()
}

#[test]
fn each_pose_uses_64_texels_per_block_even_on_rotated_necks() {
    use bevy::mesh::VertexAttributeValues;
    for species in Species::ALL {
        for frame in Pose::sequence(species) {
            let mesh = animal(species, frame);
            let xyz = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!()
            };
            assert_eq!(xyz.len(), uv.len());
            assert!(uv.iter().flatten().all(|v| (0.0..=1.).contains(v)));
            for (points, tex) in xyz.as_chunks::<4>().0.iter().zip(uv.as_chunks::<4>().0) {
                for i in 1..4 {
                    let d = Vec3::from(points[0]).distance(points[i].into());
                    let t =
                        ((Vec2::from(tex[0]) - Vec2::from(tex[i])) * Vec2::new(2., 1.)).length();
                    assert!((d - t).abs() < 0.00001, "{species:?} {frame:?}");
                }
            }
        }
    }
}
