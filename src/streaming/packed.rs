//! Exact integer encoding for voxel walls and straight trunks. Validate the
//! entire layer before replacing its attributes. Hand-shaped geometry and
//! fractional details keep Bevy's ordinary floating-point vertex path.
use super::*;
use bevy::{
    mesh::{MeshTag, MeshVertexAttribute, VertexAttributeValues},
    render::render_resource::VertexFormat,
};

pub(super) fn tag(key: IVec2) -> MeshTag {
    // At most 8192 chunks across. A signed 16-bit pair leaves room for
    // either edge and is shared by every translated copy of the same mesh.
    MeshTag(u32::from(key.x as u16) | (u32::from(key.y as u16) << 16))
}

fn pack(p: [f32; 3], n: [i8; 4], origin: Vec2) -> Option<(u32, u8)> {
    let normal = match n {
        [127, 0, 0, _] => 0,
        [-127, 0, 0, _] => 1,
        [0, 127, 0, _] => 2,
        [0, -127, 0, _] => 3,
        [0, 0, 127, _] => 4,
        [0, 0, -127, _] => 5,
        _ => return None,
    };
    // Eleven bits per horizontal coordinate in 1/64 block units. Split
    // height between the top ten bits and the five unused bits in alpha.
    let x = (p[0] - origin.x) * 64.;
    let z = (p[2] - origin.y) * 64.;
    let y = p[1] * 32.;
    let xi = x as u32;
    let zi = z as u32;
    let yi = y as i32;
    if xi as f32 != x
        || zi as f32 != z
        || yi as f32 != y
        || xi >= 2048
        || zi >= 2048
        || !(world::MIN_Y * 32..(world::MIN_Y + 1024) * 32).contains(&yi)
    {
        return None;
    }
    let h = (yi - world::MIN_Y * 32) as u32;
    Some((
        xi | zi << 11 | (h >> 5) << 22,
        ((h as u8 & 31) << 3) | normal,
    ))
}

impl Layer<Mesh> {
    pub(super) fn terrain(mesh: Mesh, key: IVec2) -> Self {
        // Compute bounds in world units before replacing the coordinate array.
        let mut layer = Self::new(mesh);
        let mesh = &mut layer.mesh;
        let origin = (key * world::CHUNK).as_vec2();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return layer;
        };
        let Some(VertexAttributeValues::Snorm8x4(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            return layer;
        };
        if positions.is_empty() || positions.len() != normals.len() {
            return layer;
        }
        let mut packed = Vec::with_capacity(positions.len());
        let mut alpha = Vec::with_capacity(positions.len());
        for (&p, &n) in positions.iter().zip(normals) {
            let Some((point, code)) = pack(p, n, origin) else {
                return layer;
            };
            packed.push(point);
            alpha.push(code);
        }
        let Some(VertexAttributeValues::Unorm8x4(colors)) =
            mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR)
        else {
            return layer;
        };
        for (c, a) in colors.iter_mut().zip(alpha) {
            debug_assert_eq!(c[3], 255);
            c[3] = a;
        }
        mesh.remove_attribute(Mesh::ATTRIBUTE_NORMAL);
        mesh.insert_attribute(
            MeshVertexAttribute {
                format: VertexFormat::Uint32,
                ..Mesh::ATTRIBUTE_POSITION
            },
            VertexAttributeValues::Uint32(packed),
        );
        layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_vertices_at_world_limits_and_fallback_for_slanted_details() {
        for key in [IVec2::new(-4096, 4095), IVec2::new(243, -18), IVec2::ZERO] {
            let origin = (key * world::CHUNK).as_vec2();
            let t = tag(key).0;
            assert_eq!((t as i16 as i32, (t >> 16) as i16 as i32), (key.x, key.y));
            for height in [-256., -41.5, -1. / 32., 0., 0.25, 400., 513.] {
                let p = [origin.x + 3. / 64., height, origin.y + 16.];
                let (v, c) = pack(p, [0, 0, -127, 0], origin).unwrap();
                assert_eq!(c & 7, 5);
                assert_eq!(
                    [
                        origin.x + (v & 2047) as f32 / 64.,
                        (v >> 22) as f32 - 256. + (c >> 3) as f32 / 32.,
                        origin.y + ((v >> 11) & 2047) as f32 / 64.
                    ],
                    p
                );
            }
        }
        assert!(pack([0.1, 0., 0.], [0, 127, 0, 0], Vec2::ZERO).is_none());
        assert!(pack([0.; 3], [0, 125, 2, 0], Vec2::ZERO).is_none());
    }
}
