//! Continuous terrain elevations and periodic continental outlines.
use super::*;
// Continuous elevations let adjacent columns agree on soil and snow cover
// even when the slope crosses an integer voxel height every other step.
#[derive(Clone, Copy)]
pub(super) struct Relief {
    pub(super) land: f32,
    pub(super) elevation: f32,
    pub(super) folds: f32,
    pub(super) grain: f32,
    pub(super) basin: f32,
    pub(super) distance: f32,
    pub(super) lake: bool,
    pub(super) exposed: bool,
}

struct CachedRelief {
    key: (Settings, u32, IVec2),
    relief: Relief,
}

thread_local! {
    // Neighbouring slope tests need the continuous height, before rounding to blocks.
    static RELIEF: std::cell::RefCell<[Option<CachedRelief>; GROUND_SIZE]> = const {
        std::cell::RefCell::new([const {None}; GROUND_SIZE])
    };
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Clone, Copy)]
struct Ridge {
    id: u32,
    axis: Vec2,
    shoulder: Vec2,
    spur: Vec2,
}

impl Ridge {
    fn for_plate(id: u32) -> Self {
        // Orientation and side summits are common to a whole continent.
        thread_local! {
            static LAST: std::cell::Cell<Option<Ridge>> = const { std::cell::Cell::new(None) };
        }
        LAST.with(|slot| {
            if let Some(ridge) = slot.get()
                && ridge.id == id
            {
                return ridge;
            }
            let v = hash(id, 391, 8);
            let ridge = Self {
                id,
                axis: Vec2::from_angle((id >> 16) as f32 * (std::f32::consts::TAU / 65536.)),
                shoulder: Vec2::new(-42. - (v & 15) as f32, ((v >> 4) & 31) as f32 - 16.),
                spur: Vec2::new(
                    -110. - ((v >> 9) & 63) as f32,
                    267. + ((v >> 15) & 63) as f32,
                ),
            };
            slot.set(Some(ridge));
            ridge
        })
    }
}

struct Plate {
    id: u32,
    local: Vec2,
    scale: f32,
    inland: f32,
}

impl Plate {
    fn massif(&self, folds: f32, grain: f32, ridge: impl FnOnce() -> f32) -> f32 {
        let ridge_shape = Ridge::for_plate(self.id);
        let q = self.local / self.scale;
        let axis = ridge_shape.axis;
        let peak = Vec2::new(q.dot(axis) - 590., q.dot(axis.perp()));
        let flank = peak - ridge_shape.spur;
        let d = (peak * Vec2::new(1., 0.82)).length();
        let spur = flank.length() + 85.;
        if d.min(spur) >= 615. {
            return 0.;
        }
        // A short broken crest on one side of the main peak drops into
        // a saddle. Fade its influence well before the lower foothills.
        let mut radius = d.min(spur);
        if d < 210. {
            let crown = peak - ridge_shape.shoulder;
            let shoulder =
                Vec2::new(crown.x * 0.89, crown.y + 0.32 * crown.x).length() + 18. + folds * 6.;
            let saddle = (18. - (d - shoulder).abs()).max(0.);
            let crest = d.min(shoulder) - saddle * saddle / 72.;
            radius = crest.lerp(radius, smooth((d - 78.) / 132.));
        }
        let t = radius / 615.;
        let envelope = (1. - t) * (1. - t * t);
        // Separate gullies near the crest, then merge them into the
        // foothills. Width increases with distance along a drainage line.
        let flute = |ray: Vec2| {
            let length = ray.length();
            let fan = ray * (4.8 / length.max(1.)) + Vec2::splat(8. + folds * 0.21);
            World::interpolate(self.id, 9021, fan, 16) * (length * 0.17).min(23.)
        };
        let blend = smooth(0.5 + (d - spur) / 70.);
        let flutes = if blend == 0. {
            flute(peak)
        } else if blend == 1. {
            flute(flank)
        } else {
            flute(peak).lerp(flute(flank), blend)
        };
        let channels = (ridge() + folds * 0.17 + grain * 0.045).abs().min(0.75);
        let erosion = smooth(radius / 115.) * channels * 74.
            + smooth(radius / 32.) * (folds * 6. + grain * 2.6)
            + flutes;
        self.scale.min(1.) * envelope * (414. - erosion)
    }
}

impl World {
    pub(super) fn relief(&self, seed: u32, p: IVec2) -> Relief {
        RELIEF.with_borrow_mut(|table| {
            let slot = &mut table[ground_index(p)];
            let key = (self.settings, seed, p);
            if let Some(hit) = slot
                && hit.key == key
            {
                return hit.relief;
            }
            let relief = self.sample_relief(seed, p);
            *slot = Some(CachedRelief { key, relief });
            relief
        })
    }

    // Each plate contains a dry interior and an uninterrupted ring of ocean.
    // Sample the outline along a projected ray so it has just one coast per
    // direction. Inland basins never affect the ocean mask.
    fn plate(&self, seed: u32, p: IVec2) -> Plate {
        if self.settings.radius < 256 {
            return Plate {
                id: seed,
                local: p.as_vec2(),
                scale: 0.,
                inland: 100.,
            };
        }
        let width = (2 * self.settings.radius) as f32;
        let count = (width / 3400.).round().max(1.) as i32;
        let size = width / count as f32;
        let cell = (p.as_vec2() / size).round().as_ivec2();
        let id = hash(
            seed ^ 0x7ae1,
            cell.x.rem_euclid(count),
            cell.y.rem_euclid(count),
        );
        let jitter = Vec2::new((id & 255) as f32, ((id >> 8) & 255) as f32) / 255. - 0.5;
        let local = p.as_vec2() - (cell.as_vec2() + jitter * 0.08) * size;
        let radius = local.length();
        let scale = size / 3400.;
        let coast = if radius < size * 0.14 {
            size * 0.30
        } else {
            // The projected coordinates are independent of plate size.
            let ray = local / radius;
            let sample =
                |scale, salt| Self::interpolate(id, salt, ray * scale + Vec2::splat(32.), 64);
            let outline =
                sample(2.4, 2692) * 0.092 + sample(7.5, 2693) * 0.035 + sample(27., 2694) * 0.011;
            size * (0.353 + outline).clamp(0.255, 0.415)
        };
        Plate {
            id,
            local,
            scale,
            inland: coast - radius,
        }
    }

    fn sample_relief(&self, seed: u32, p: IVec2) -> Relief {
        let noise = |size, salt| self.noise(seed, p, size, salt);
        let folds = noise(28, 456);
        let grain = noise(10, 789);
        let distance = p.as_vec2().length();
        let plate = self.plate(seed, p);
        let land = noise(173, 123);
        let basin = noise(61, 2641) + 0.12 * grain;
        let scale = plate.scale.min(1.);
        let mut h;
        let mut exposed = false;
        if plate.inland < 0. {
            // A shallow shelf gives way to the continental slope and the abyss.
            let offshore = -plate.inland;
            let shelf = smooth(offshore / (58. * scale));
            let trench = smooth((offshore - 32. * scale) / (120. * scale));
            h = -1.
                - shelf * (11. + 2. * folds)
                - trench * (118. + 33. * land + 6. * folds + 2. * grain) * scale.sqrt();
        } else {
            let hills = land.max(0.).powi(2);
            let plain = 7. + land * 5. + hills * 22. + folds * (1.7 + 4. * hills) + grain * 0.6;
            let lake_bed = 10. + basin * 23. + 13. * land.max(0.);
            let lowland = plain.min(lake_bed);
            let coastal = smooth(plate.inland / (78. * scale).max(15.));
            h = (-1_f32).lerp(lowland, coastal);
            if scale > 0. && distance > 60. * scale {
                let lift = plate.massif(folds, grain, || noise(95, 4035));
                let approach = smooth((distance - 60. * scale) / (180. * scale));
                // Depressions and hills on the plain die out at the crest.
                h = h.lerp(h.clamp(-2., 22.), smooth((lift - 265.) / 112.));
                h += lift * approach * smooth(plate.inland / (310. * scale));
            }
            if (3.0..36.).contains(&h)
                && distance > 55.
                && let Some((floor, roof)) = self.gallery(seed, p)
                && floor >= 2
                && floor <= h.round() as i32
                && roof >= h.round() as i32
            {
                h = floor as f32 - 1.;
                exposed = true;
            }
        }
        // Keep the starting supplies dry, even on a pocket-sized map.
        let starter = (self.settings.radius as f32 / 64.).min(1.);
        h = 3_f32.lerp(h, smooth((distance - 4.5) / (31. * starter)));
        let at = Vec2::new((seed % 13) as f32 - 6., -31.);
        let r = ((p.as_vec2() / starter - at) * Vec2::new(0.73, 1.)).length()
            + grain * 2.2
            + folds * 2.;
        let pond = r < 27. && p.abs().max_element() > 3;
        if pond {
            let shore = ((r - 13.) * 0.65).clamp(-7. * starter.sqrt(), 4.);
            let weight = (1. - smooth((r - 18.) / 9.)) * smooth((distance / starter - 9.) / 6.);
            h = h.lerp(shore, weight);
        }
        Relief {
            land,
            elevation: h,
            folds,
            grain,
            basin,
            distance,
            lake: plate.inland >= 0.,
            exposed,
        }
    }

    pub(super) fn downhill_drop(&self, seed: u32, p: IVec2, elevation: f32) -> f32 {
        let mut drop = 0_f32;
        for dir in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let q = p + dir;
            if let Some(q) = self.settings.canonical(IVec3::new(q.x, 0, q.y)) {
                let q = q.xz();
                drop = drop.max(elevation - self.relief(seed, q).elevation);
                if drop > 4. {
                    break;
                }
            }
        }
        drop
    }
}
