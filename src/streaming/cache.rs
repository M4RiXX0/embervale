//! Direct-mapped disk cache for unedited, distant chunks. The near mesh,
//! collision, gameplay, save data and CPU occluders never come from disk.
use super::*;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, MeshVertexAttribute, VertexAttributeValues as Values},
    render::render_resource::{PrimitiveTopology, VertexFormat},
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
    sync::Arc,
};

// Bump when changing generators, mesh layouts, tile UVs or water geometry.
// One file per (x mod 32, z mod 32) bounds usage across all worlds to 192 MiB.
const VERSION: u32 = 2;
const LIMIT: usize = 192 * 1024;
type Layers = (world::TerrainLayers, Option<Mesh>);

#[derive(Resource, Clone, Default)]
pub struct GeometryCache(Option<Arc<PathBuf>>);

impl GeometryCache {
    pub fn new(enabled: bool) -> Self {
        let path = crate::paths::data().join(".cache/terrain");
        Self((enabled && std::fs::create_dir_all(&path).is_ok()).then(|| Arc::new(path)))
    }

    fn entry(&self, snapshot: &world::World, key: IVec2, far: bool) -> Option<(PathBuf, u64)> {
        let root = self.0.as_ref()?;
        if !far {
            return None;
        }
        let mut hash = DefaultHasher::new();
        let s = snapshot.settings;
        (
            VERSION,
            cfg!(target_endian = "big"),
            snapshot.pristine_seed()?,
            snapshot.generator as u8,
            s.radius,
            s.wrap,
            key.x,
            key.y,
        )
            .hash(&mut hash);
        let slot = (key.x & 31) + (key.y & 31) * 32;
        Some((root.join(format!("{slot:03x}.mesh")), hash.finish()))
    }

    pub(super) fn layers(&self, w: &world::World, key: IVec2, far: bool) -> (Layers, bool) {
        let entry = self.entry(w, key, far);
        if let Some((path, stamp)) = &entry
            && let Ok(data) = crate::paths::read_limited(path, LIMIT)
            && let Some(layers) = decode(&data, *stamp)
        {
            return (layers, true);
        }
        let layers = (w.terrain_layers(key, far), w.water_mesh(key));
        if let Some((path, stamp)) = entry
            && let Some(bytes) = encode(&layers, stamp)
        {
            let _ = crate::paths::replace_cache(&path, &bytes);
        }
        (layers, false)
    }
}

fn checksum(payload: &[u8]) -> u64 {
    let mut hash = DefaultHasher::new();
    hash.write(payload);
    hash.finish()
}

fn encode((terrain, water): &Layers, stamp: u64) -> Option<Vec<u8>> {
    let mut bytes = stamp.to_ne_bytes().to_vec();
    for mesh in [
        Some(&terrain.surface),
        terrain.deep.as_ref(),
        terrain.field.as_ref(),
        water.as_ref(),
    ] {
        let Some(mesh) = mesh else {
            bytes.extend_from_slice(&u32::MAX.to_ne_bytes());
            continue;
        };
        let Indices::U16(indices) = mesh.indices()? else {
            return None;
        };
        if bytes.len() + mesh.get_vertex_buffer_size() + indices.len() * 2 + 16 > LIMIT {
            return None;
        }
        bytes.extend_from_slice(&(mesh.count_vertices() as u32).to_ne_bytes());
        bytes.extend_from_slice(&(indices.len() as u32).to_ne_bytes());
        for attr in [
            Mesh::ATTRIBUTE_POSITION,
            Mesh::ATTRIBUTE_COLOR,
            Mesh::ATTRIBUTE_UV_0,
            Mesh::ATTRIBUTE_NORMAL,
        ] {
            if let Some(values) = mesh.attribute(attr) {
                bytes.extend_from_slice(values.get_bytes());
            }
        }
        bytes.extend_from_slice(bytemuck::cast_slice(indices));
    }
    bytes.extend_from_slice(&checksum(&bytes).to_ne_bytes());
    (bytes.len() <= LIMIT).then_some(bytes)
}

fn array<T: bytemuck::Pod>(bytes: &mut &[u8], n: usize) -> Option<Vec<T>> {
    let size = n.checked_mul(size_of::<T>())?;
    Some(bytemuck::pod_collect_to_vec(bytes.split_off(..size)?))
}

fn decode(data: &[u8], stamp: u64) -> Option<Layers> {
    let (payload, sum) = data.split_last_chunk::<8>()?;
    let mut bytes = payload;
    if bytes.split_off(..8)? != stamp.to_ne_bytes() || checksum(payload) != u64::from_ne_bytes(*sum)
    {
        return None;
    }
    // Read each bounded slice before allocating. Never trust a count or
    // submit out-of-range indices, even if the checksum matches.
    let mut layer = |uv: bool, normal: bool| -> Option<Option<Mesh>> {
        let count = u32::from_ne_bytes(bytes.split_off(..4)?.try_into().ok()?);
        if count == u32::MAX {
            return Some(None);
        }
        let n = count as usize;
        let m = u32::from_ne_bytes(bytes.split_off(..4)?.try_into().ok()?) as usize;
        let points = array::<[f32; 3]>(&mut bytes, n)?;
        if points
            .iter()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() >= 100_000.)
        {
            return None;
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(
            MeshVertexAttribute {
                format: VertexFormat::Unorm8x4,
                ..Mesh::ATTRIBUTE_COLOR
            },
            Values::Unorm8x4(array(&mut bytes, n)?),
        );
        if uv {
            mesh.insert_attribute(
                MeshVertexAttribute {
                    format: VertexFormat::Unorm16x2,
                    ..Mesh::ATTRIBUTE_UV_0
                },
                Values::Unorm16x2(array(&mut bytes, n)?),
            );
        }
        if normal {
            mesh.insert_attribute(
                MeshVertexAttribute {
                    format: VertexFormat::Snorm8x4,
                    ..Mesh::ATTRIBUTE_NORMAL
                },
                Values::Snorm8x4(array(&mut bytes, n)?),
            );
        }
        let indices = array::<u16>(&mut bytes, m)?;
        if !m.is_multiple_of(3) || indices.iter().any(|&v| v as usize >= n) {
            return None;
        }
        Some(Some(mesh.with_inserted_indices(Indices::U16(indices))))
    };
    let terrain = world::TerrainLayers {
        surface: layer(true, true)??,
        deep: layer(true, true)?,
        field: layer(true, false)?,
        slabs: default(),
    };
    let water = layer(false, false)?;
    bytes.is_empty().then_some((terrain, water))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::Instant};

    fn temporary(name: &str) -> (PathBuf, GeometryCache) {
        let root = std::env::temp_dir().join(format!("embervale-{name}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        (root.clone(), GeometryCache(Some(Arc::new(root))))
    }

    #[test]
    fn cached_geometry_matches_fresh_layers_and_recovers_after_corruption() {
        let (root, disk) = temporary("geometry");
        let world = world::World::generate(123, default());
        let (mut count, mut meadow, mut lake) = (0, false, false);
        for i in -12..12 {
            let key = IVec2::new(i, i);
            let (fresh, hit) = disk.layers(&world, key, true);
            assert!(!hit && fresh.0.slabs.is_empty());
            let Some(bytes) = encode(&fresh, 1) else {
                continue;
            };
            let (warm, hit) = disk.layers(&world, key, true);
            assert!(hit);
            assert_eq!(encode(&warm, 1).unwrap(), bytes);
            count += 1;
            meadow |= warm.0.field.is_some();
            lake |= warm.1.is_some();
            let (path, stamp) = disk.entry(&world, key, true).unwrap();
            fs::write(&path, [1; 16]).unwrap();
            assert!(!disk.layers(&world, key, true).1);
            let mut raw = fs::read(&path).unwrap();
            assert!(decode(&raw, stamp).is_some());
            raw[10] ^= 0x40;
            assert!(decode(&raw, stamp).is_none());
            raw[8..12].copy_from_slice(&(u32::MAX - 1).to_ne_bytes());
            let end = raw.len() - 8;
            let sum = checksum(&raw[..end]);
            raw[end..].copy_from_slice(&sum.to_ne_bytes());
            assert!(decode(&raw, stamp).is_none());
            if count >= 4 && meadow && lake {
                break;
            }
        }
        fs::remove_dir_all(root).unwrap();
        assert!(
            count >= 4 && meadow && lake,
            "{count}, meadow={meadow}, lake={lake}"
        );
    }

    #[test]
    fn key_depends_on_world_and_skips_edited_halo_including_wrap() {
        let disk = GeometryCache(Some(Arc::new(PathBuf::new())));
        let settings = world::Settings {
            radius: 32,
            wrap: true,
        };
        let mut world = world::World::generate(123, settings);
        let k = IVec2::new(1, 0);
        let key = |w: &world::World| disk.entry(&w.mesh_snapshot(k), k, true);
        let a = key(&world).unwrap();
        assert!(disk.entry(&world, k, false).is_none());
        assert!(key(&world::World::default()).is_none());
        assert_ne!(key(&world::World::generate(124, settings)).unwrap(), a);
        let collision = disk.entry(&world, k + IVec2::X * 32, true).unwrap();
        assert_eq!(collision.0, a.0);
        assert_ne!(collision.1, a.1);
        world.generator = world::Generator::Legacy;
        assert_ne!(key(&world).unwrap(), a);
        world.generator = world::Generator::Wild;
        world.settings.wrap = false;
        assert_ne!(key(&world).unwrap(), a);
        world.settings.wrap = true;
        world.set(IVec3::new(0, 100, 2), Some(world::Block::Stone));
        assert_eq!(key(&world).unwrap(), a);
        world.set(IVec3::new(-32, 100, 2), Some(world::Block::Stone));
        assert!(key(&world).is_none());
    }

    #[test]
    #[ignore = "release measurement with a temporary disk cache"]
    fn distant_geometry_benchmark() {
        let (root, disk) = temporary("geometry-bench");
        let w = world::World::generate(123, default());
        let build = |cache: &GeometryCache| {
            let start = Instant::now();
            let mut hits = 0;
            for x in -8..8 {
                for z in -8..8 {
                    let k = IVec2::new(x, z);
                    let mesh = Upload::build(w.mesh_snapshot(k), k, true, cache);
                    hits += usize::from(mesh.cached);
                    std::hint::black_box(mesh);
                }
            }
            eprintln!("{:?}, {hits}/256 cached", start.elapsed());
        };
        build(&default());
        build(&disk);
        for _ in 0..3 {
            build(&disk);
            build(&default());
        }
        fs::remove_dir_all(root).unwrap();
    }
}
