//! Land predators use the same metre-to-texel ratio as the rest of the herd.
//! Model space is centred between the paws. Positive Z faces the prey.
use super::{Mesh, Paint, Painted, Pose, Quat, Species, Transform, Vec3};

fn limb(m: &mut Painted, color: Paint, root: Vec3, tip: Vec3, width: f32, depth: f32) {
    let v = tip - root;
    let cube = m
        .make_cube(color, [0.; 3], [width, v.length() + 0.045, depth])
        .transformed_by(
            Transform::from_translation((root + tip) * 0.5)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, v.normalize())),
        );
    m.merge(cube);
}

pub(super) fn model(species: Species, frame: Pose) -> Mesh {
    let mut m = Painted::default();
    let b = species.body(frame).unwrap();
    let bear = species == Species::Bear;
    let rush = matches!(frame, Pose::Charge(_));
    let stride = frame.phase();
    let (coat, dark, ruff, light) = if bear {
        (Paint::Coat, Paint::DarkBear, Paint::Ruff, Paint::Muzzle)
    } else {
        (Paint::Coat, Paint::DarkWolf, Paint::Saddle, Paint::Chin)
    };
    let mid = b.belly + b.depth * 0.5;
    let w = b.width;
    let l = b.length;
    let d = b.depth;
    // Overlapping ribs, shoulders and haunches, with a shorter dark saddle.
    // None spans over a metre, even on a full-grown bear.
    m.add(coat, [0., mid, 0.12 * l], [w, d * 0.82, l * 0.65]);
    m.add(
        coat,
        [0., mid - 0.012, -0.26 * l],
        [w * 0.91, d * 0.90, l * 0.49],
    );
    m.add(
        if bear { dark } else { light },
        [0., mid - d * 0.37, 0.035 * l],
        [w * 0.84, d * 0.255, l * 0.685],
    );
    m.add(
        if bear { coat } else { ruff },
        [0., mid + d * 0.34, -0.117 * l],
        [w * 0.87, d * 0.35, l * 0.64],
    );
    m.add(
        dark,
        [0., mid + d * 0.47, -0.123 * l],
        [w * 0.60, 0.059, l * 0.50],
    );
    let mane = if bear { ruff } else { coat };
    m.add(
        mane,
        [0., mid + 0.12 * d, 0.315 * l],
        [w * 1.065, d * 0.95, l * 0.354],
    );
    m.add(
        mane,
        [0., mid + 0.51 * d, 0.251 * l],
        [w * 0.84, 0.30 * d, l * 0.31],
    );
    m.add(
        if bear { coat } else { light },
        [0., mid - 0.06 * d, l * 0.458],
        [w * 0.79, 0.78 * d, 0.174 * l],
    );
    limb(
        &mut m,
        mane,
        b.shoulder - Vec3::Z * 0.08,
        b.shoulder.lerp(b.face, 0.70),
        w * 0.72,
        d * 0.55,
    );
    if bear {
        // Shoulder hump, short round tail and a pale collar under the chin.
        m.add(ruff, [0., mid + 0.52, 0.30], [0.48, 0.15, 0.29]);
        m.add(ruff, [0., mid + 0.39, 0.475], [0.46, 0.154, 0.25]);
        for s in [-1., 1.] {
            m.add(coat, [0.27 * s, mid + 0.12, 0.601], [0.141, 0.441, 0.201]);
            m.add(ruff, [0.291 * s, mid - 0.058, 0.675], [0.126, 0.233, 0.13]);
        }
        m.add(coat, [0., mid + 0.071, -0.69], [0.195, 0.19, 0.18]);
        m.add(ruff, [0., mid - 0.14, 0.703], [0.42, 0.145, 0.095]);
        m.add(light, [0., mid - 0.22, 0.712], [0.27, 0.072, 0.076]);
    } else {
        // A hinged brush with a soft lateral swing, raised during a pounce.
        let swish = 0.11 * stride.sin();
        let lift = if rush { 0.142 } else { 0. };
        let root = Vec3::new(0., mid + 0.12, -0.355);
        let joint = Vec3::new(swish * 0.6, mid + lift - 0.008, -0.62);
        let end = Vec3::new(swish, mid + lift * 1.75 - 0.214, -0.785);
        limb(&mut m, ruff, root, joint, 0.142, 0.145);
        limb(&mut m, coat, joint, end, 0.17, 0.162);
        limb(
            &mut m,
            dark,
            end,
            end + Vec3::new(0.018, lift - 0.14, -0.14),
            0.108,
            0.12,
        );
        m.add(light, [0., 0.495, 0.429], [0.24, 0.21, 0.126]);
    }

    for side in [-1., 1.] {
        // Loose guard hairs, shoulder markings and a broken flank stripe.
        for (i, t) in [0.26, 0.32, 0.38].into_iter().enumerate() {
            let strand = if bear {
                coat
            } else if i == 2 {
                light
            } else {
                ruff
            };
            m.add(
                strand,
                [side * w * 0.52, mid + d * (0.32 - 0.115 * i as f32), l * t],
                [w * 0.095, d * 0.25, 0.076],
            );
        }
        m.add(
            if bear { dark } else { light },
            [side * w * 0.498, mid - d * 0.28, 0.022 * l],
            [0.025, d * 0.112, l * 0.33],
        );

        for end in [-1., 1.] {
            let x = w * 0.327 * side;
            let z = l * 0.31 * end;
            let width = if bear { 0.233 } else { 0.10 };
            // Diagonal paws work in pairs. A paw lifts only on the return
            // stroke. Rotate solid joints rather than stretching the paw.
            let beat = side * end;
            let reach = if rush { 0.21 } else { 0.135 };
            let swing = beat * stride.sin() * reach;
            let lift = if matches!(frame, Pose::Graze(_)) {
                0.
            } else {
                (beat * stride.cos()).max(0.) * reach * 0.65
            };
            let hip = Vec3::new(x, mid + 0.014, z);
            let bend = Vec3::new(
                x,
                b.belly * 0.69 + lift * 0.58,
                z + swing * 0.38 - end * 0.06,
            );
            let ankle = Vec3::new(x, 0.068 + lift, z + swing);
            limb(
                &mut m,
                if bear { coat } else { ruff },
                hip,
                bend,
                width * 1.29,
                width * 1.46,
            );
            limb(
                &mut m,
                if bear { dark } else { light },
                bend,
                ankle,
                width * 0.85,
                width * 0.92,
            );
            let foot = Vec3::new(
                x,
                lift + if bear { 0.06 } else { 0.044 },
                ankle.z + width * 0.25,
            );
            m.add(
                if bear { dark } else { light },
                foot.to_array(),
                [width * 1.12, if bear { 0.125 } else { 0.086 }, width * 1.41],
            );
            if bear {
                for toe in [-1., 0., 1.] {
                    m.add(
                        Paint::Claw,
                        [x + toe * 0.069, lift + 0.04, foot.z + 0.181],
                        [0.03, 0.036, 0.07],
                    );
                }
            } else {
                m.add(ruff, [x, lift + 0.039, foot.z + 0.068], [0.09, 0.05, 0.031]);
            }
        }
    }

    // The local head origin is shared with the targeting box.
    let mut head = |color, xyz: [f32; 3], size: [f32; 3]| {
        m.add(
            color,
            (b.face + Vec3::from(xyz) * b.head).to_array(),
            size.map(|v| v * b.head),
        );
    };
    head(coat, [0., 0., 0.], [1., 0.83, 0.83]);
    head(mane, [0., 0.28, -0.02], [0.86, 0.43, 0.76]);
    head(light, [0., -0.12, 0.313], [0.78, 0.385, 0.263]);
    head(light, [0., -0.09, 0.54], [0.61, 0.29, 0.43]);
    head(Paint::Shadow, [0., -0.235, 0.607], [0.546, 0.083, 0.359]);
    head(
        if bear { ruff } else { light },
        [0., if rush { -0.433 } else { -0.32 }, 0.51],
        [0.487, 0.16, 0.44],
    );
    head(Paint::Shadow, [0., 0.027, 0.756], [0.41, 0.202, 0.149]);
    head(Paint::Highlight, [0., 0.101, 0.825], [0.216, 0.04, 0.045]);
    if rush {
        head(Paint::Lip, [0., -0.31, 0.51], [0.403, 0.20, 0.24]);
        head(Paint::Tongue, [0., -0.36, 0.624], [0.27, 0.043, 0.18]);
    }
    for side in [-1., 1.] {
        if bear {
            head(dark, [side * 0.423, 0.421, -0.12], [0.255, 0.275, 0.24]);
            head(dark, [side * 0.423, 0.55, -0.12], [0.174, 0.133, 0.185]);
            head(
                Paint::Inner,
                [side * 0.421, 0.468, 0.015],
                [0.15, 0.16, 0.071],
            );
            head(ruff, [side * 0.453, -0.101, -0.012], [0.22, 0.376, 0.62]);
        } else {
            let back = if rush { 0.135 } else { 0. };
            head(
                dark,
                [side * 0.34, 0.489 - back, -0.119 - back],
                [0.275, 0.365, 0.278],
            );
            head(
                ruff,
                [side * 0.377, 0.735 - back, -0.125 - back],
                [0.17, 0.184, 0.197],
            );
            head(
                Paint::Tuft,
                [side * 0.349, 0.501 - back, 0.024 - back],
                [0.16, 0.28, 0.05],
            );
            head(light, [side * 0.42, -0.145, 0.20], [0.29, 0.38, 0.412]);
            head(coat, [side * 0.52, -0.142, 0.008], [0.168, 0.237, 0.48]);
            head(light, [side * 0.446, -0.38, 0.066], [0.168, 0.15, 0.341]);
        }
        let x = 0.309 * side;
        head(dark, [x, 0.201, 0.426], [0.305, 0.206, 0.121]);
        head(Paint::Honey, [x, 0.15, 0.491], [0.175, 0.155, 0.07]);
        head(
            Paint::Shadow,
            [x - side * 0.025, 0.157, 0.531],
            [0.101, 0.138, 0.049],
        );
        head(
            Paint::Bone,
            [x + side * 0.025, 0.212, 0.563],
            [0.059, 0.055, 0.043],
        );
        head(
            if bear { dark } else { ruff },
            [x - side * 0.032, 0.291, 0.488],
            [0.255, 0.084, 0.059],
        );
        // Nose leather, paired nostrils and stepped cheek tufts.
        head(
            Paint::Shadow,
            [side * 0.119, 0.034, 0.841],
            [0.085, 0.07, 0.042],
        );
        for i in 0..3 {
            let t = i as f32;
            head(
                if bear { ruff } else { light },
                [
                    side * (0.444 + t * 0.043),
                    -0.05 - t * 0.093,
                    0.18 - t * 0.13,
                ],
                [0.18, 0.157, 0.34],
            );
        }
        if rush {
            head(
                Paint::Bone,
                [side * 0.209, -0.263, 0.748],
                [0.087, 0.198, 0.077],
            );
        }
    }
    m.finish()
}
