use std::{
    env, fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

fn var(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}
pub fn assets() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let exe = env::current_exe().expect("Brak ścieżki programu");
        let bin = exe.parent().unwrap();
        let candidates = [
            bin.join("assets"),
            bin.join("../Resources/assets"),
            bin.join("../../assets"),
            PathBuf::from("assets"),
        ];
        candidates
            .into_iter()
            .find(|dir| dir.join("ui/menu/Lato-Bold.ttf").is_file())
            .and_then(|dir| std::path::absolute(dir).ok())
            .expect("Nie znaleziono assets obok programu")
    })
}
pub fn data() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        if let Some(dir) = var("EMBERVALE_DATA") {
            return dir;
        }
        let base = assets().parent().unwrap();
        if base.join("Cargo.toml").is_file()
            || base.join(crate::library::save_dir()).is_dir()
            || base.join("portable.txt").is_file()
        {
            return base.to_owned();
        }
        let user = if cfg!(target_os = "windows") {
            var("LOCALAPPDATA").or_else(|| var("APPDATA"))
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|p| p.join("Library/Application Support"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|p| p.join(".local/share")))
        };
        user.map(|p| p.join("Embervale"))
            .unwrap_or_else(|| base.to_owned())
    })
}
pub fn settings(file: &str, content: String) -> std::io::Result<()> {
    fs::create_dir_all(data())?;
    let dest = data().join(file);
    replace(&dest, content.as_bytes())
}

use std::io::{self, Read, Write};

// Check before opening special files, and bound the read even if the file grows.
pub fn read_limited(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected regular file",
        ));
    }
    let too_large = || io::Error::new(io::ErrorKind::InvalidData, "File too large");
    if meta.len() > limit as u64 {
        return Err(too_large());
    }
    let file = fs::File::open(path)?;
    let opened = file.metadata()?;
    if !opened.is_file() || opened.len() > limit as u64 {
        return Err(too_large());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (meta.dev(), meta.ino()) != (opened.dev(), opened.ino()) {
            return Err(io::Error::other("File changed while opening"));
        }
    }
    let mut bytes = Vec::with_capacity(opened.len() as usize + 1);
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(too_large());
    }
    Ok(bytes)
}
pub fn read_config(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read_limited(path.as_ref(), 1024 * 1024)?)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Disposable raw pixels. Keep the input signature and pixel checksum in
/// the same atomic replacement, even when two clients start at once.
pub fn baked_pixels(
    path: &Path,
    inputs: impl std::hash::Hash,
    size: usize,
    bake: impl FnOnce() -> Vec<u8>,
) -> Vec<u8> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    inputs.hash(&mut hash);
    let signature = |pixels: &[u8]| {
        let mut h = hash.clone();
        pixels.hash(&mut h);
        h.finish().to_le_bytes()
    };
    if let Ok(mut bytes) = read_limited(path, size + 8)
        && bytes.len() == size + 8
        && signature(&bytes[..size]) == bytes[size..]
    {
        bytes.truncate(size);
        return bytes;
    }
    let mut bytes = bake();
    assert_eq!(bytes.len(), size);
    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_ok()
    {
        bytes.extend_from_slice(&signature(&bytes));
        if let Err(e) = replace(path, &bytes) {
            bevy::log::debug!("{}: {e}", path.display());
        }
        bytes.truncate(size);
    }
    bytes
}

#[test]
fn cached_pixels_rebuild_after_edits_damage_or_io_error() {
    let root = env::temp_dir().join(format!("ember-cache-{}", std::process::id()));
    let path = root.join("test.rgba");
    let bake = || vec![1, 2, 3, 4];
    assert_eq!(baked_pixels(&path, "a", 4, bake), bake());
    assert_eq!(baked_pixels(&path, "a", 4, || panic!("cache miss")), bake());
    assert_eq!(baked_pixels(&path, "b", 4, || vec![5; 4]), vec![5; 4]);
    let mut corrupt = fs::read(&path).unwrap();
    corrupt[2] ^= 0x80;
    fs::write(&path, corrupt).unwrap();
    assert_eq!(baked_pixels(&path, "b", 4, bake), bake());
    fs::write(&path, [1; 16]).unwrap();
    assert_eq!(baked_pixels(&path, "b", 4, bake), bake());
    assert_eq!(baked_pixels(&path.join("no-file"), 0, 4, bake), bake());
    fs::remove_dir_all(root).unwrap();
}

// Only remove temporary files we created. Never truncate a pre-existing path.
pub fn replace(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_file(dest, bytes, true)
}

/// Derived geometry is disposable. Atomic publication still matters for
/// concurrent readers, but it does not need a file and directory fsync per chunk.
pub fn replace_cache(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    replace_file(dest, bytes, false)
}

fn replace_file(dest: &Path, bytes: &[u8], durable: bool) -> io::Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    for _ in 0..64 {
        let tmp = dest.with_extension(format!(
            "tmp-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match fs::File::create_new(&tmp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = file
            .write_all(bytes)
            .and_then(|_| if durable { file.sync_all() } else { Ok(()) });
        drop(file);
        if let Err(e) = result.and_then(|_| fs::rename(&tmp, dest)) {
            let _ = fs::remove_file(tmp);
            return Err(e);
        }
        #[cfg(unix)]
        if durable
            && let Some(dir) = dest.parent()
            && let Err(e) = fs::File::open(dir).and_then(|dir| dir.sync_all())
        {
            bevy::log::warn!("Directory sync after rename: {e}");
        }
        return Ok(());
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[test]
fn replacement_and_read_limits() {
    let root = env::temp_dir().join(format!("ember-io-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let file = root.join("test.ron");
    let old = root.join("test.tmp");
    fs::write(&old, b"unrelated").unwrap();
    replace(&file, b"one").unwrap();
    replace(&file, b"two").unwrap();
    assert_eq!(read_limited(&file, 3).unwrap(), b"two");
    assert_eq!(
        read_limited(&file, 2).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(old).unwrap(), b"unrelated");
    let dir = root.join("folder");
    fs::create_dir(&dir).unwrap();
    assert!(replace(&dir, b"oops").is_err());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 3);
    #[cfg(unix)]
    {
        let link = root.join("link");
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert!(read_limited(&link, 10).is_err());
        replace(&link, b"other").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"two");
    }
    fs::remove_dir_all(root).unwrap();
}
