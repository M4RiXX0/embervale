use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub const SAVE_VERSION: &str = "1.0";
pub fn save_dir() -> String {
    format!("saves-v{SAVE_VERSION}")
}
pub const PAGE: usize = 5;
pub const MAX_NAME: usize = 24;
pub fn allowed(c: char) -> bool {
    c.is_alphanumeric() || " -_.,'()!".contains(c)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: usize,
    pub title: String,
    pub file: PathBuf,
    pub trash: bool,
    pub modified: SystemTime,
    pub bytes: u64,
}
fn parse(path: &Path) -> Option<(usize, String, bool)> {
    let trash = match path.extension()?.to_str()? {
        "ron" => false,
        "trash" => true,
        _ => return None,
    };
    let stem = path.file_stem()?.to_str()?.strip_prefix("world-")?;
    let mut parts = stem.splitn(2, '-');
    let id = parts.next()?.parse::<usize>().ok()?;
    if id == 0 {
        return None;
    }
    let hex = parts.next()?;
    if hex.is_empty() || !hex.len().is_multiple_of(2) || !hex.is_ascii() {
        return None;
    }
    let bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let name = String::from_utf8(bytes).ok()?;
    if !valid(&name) {
        return None;
    }
    Some((id, name, trash))
}
fn valid(name: &str) -> bool {
    name.chars().count() <= MAX_NAME
        && name.chars().all(allowed)
        && name.chars().any(char::is_alphanumeric)
}
fn filename(root: &Path, id: usize, name: &str) -> PathBuf {
    use std::fmt::Write;
    let mut hex = String::new();
    for byte in name.bytes() {
        write!(hex, "{byte:02x}").unwrap();
    }
    root.join(format!("world-{id}-{hex}.ron"))
}
pub fn scan(root: &Path) -> io::Result<Vec<Entry>> {
    let mut list = vec![];
    let dir = match fs::read_dir(root) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(list),
        Err(e) => return Err(e),
    };
    for entry in dir {
        let entry = entry?;
        let file = entry.path();
        let Some((id, title, trash)) = parse(&file) else {
            continue;
        };
        if !entry.file_type()?.is_file() {
            continue;
        }
        let meta = entry.metadata()?;
        list.push(Entry {
            id,
            title,
            file,
            trash,
            modified: meta.modified()?,
            bytes: meta.len(),
        });
    }
    list.sort_by_key(|e| (std::cmp::Reverse(e.modified), std::cmp::Reverse(e.id)));
    Ok(list)
}
pub fn root() -> PathBuf {
    crate::paths::data().join(save_dir())
}

/// Atomic save replacement changes the inode. Lock a stable sibling file
/// across the lifetime of a server, including manual saves and autosaves.
pub(crate) fn claim(path: &Path) -> io::Result<fs::File> {
    let lock = parse(path).map_or_else(
        || path.with_extension("lock"),
        |(id, ..)| path.with_file_name(format!("world-{id}.lock")),
    );
    if let Some(parent) = lock.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .truncate(false)
        .create(true)
        .open(lock)?;
    file.try_lock()
        .map_err(|_| io::Error::other("save.in_use"))?;
    Ok(file)
}
pub fn new_world(
    root: &Path,
    title: &str,
    default_name: &str,
) -> io::Result<(usize, PathBuf, String)> {
    let title = title.trim();
    let title = if title.is_empty() {
        default_name.trim()
    } else {
        title
    };
    if !valid(title) {
        return Err(io::Error::other("error.name"));
    }
    let list = scan(root)?;
    let id = list
        .iter()
        .map(|e| e.id)
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or_else(|| io::Error::other("error.id"))?;
    let taken: HashSet<_> = list
        .iter()
        .filter(|e| !e.trash)
        .map(|e| e.title.to_lowercase())
        .collect();
    let mut name = title.to_owned();
    let (base, mut number) = title
        .strip_suffix(')')
        .and_then(|s| s.rsplit_once(" ("))
        .filter(|(base, _)| valid(base.trim_end()))
        .and_then(|(base, n)| n.parse::<u128>().ok().map(|n| (base.trim_end(), n)))
        .unwrap_or((title, 0));
    while taken.contains(&name.to_lowercase()) {
        number += 1;
        let suffix = format!(" ({number})");
        let prefix: String = base.chars().take(MAX_NAME - suffix.len()).collect();
        name = format!("{}{suffix}", prefix.trim_end());
    }
    Ok((id, filename(root, id, &name), name))
}
impl Entry {
    fn destination(&self, root: &Path, title: &str) -> io::Result<PathBuf> {
        let title = title.trim();
        if !valid(title) {
            return Err(io::Error::other("error.name"));
        }
        let key = title.to_lowercase();
        if scan(root)?
            .iter()
            .any(|e| !e.trash && e != self && e.title.to_lowercase() == key)
        {
            return Err(io::Error::other("error.duplicate"));
        }
        Ok(filename(root, self.id, title))
    }
    pub fn display_title(&self, locale: &crate::i18n::Locale) -> String {
        locale.world_title(self.id, &self.title)
    }
    pub fn check(&self) -> io::Result<()> {
        let meta = self.file.symlink_metadata()?;
        if !meta.is_file() || meta.len() != self.bytes || meta.modified()? != self.modified {
            return Err(io::Error::other("error.file_changed"));
        }
        Ok(())
    }
    pub fn change(&self, name: Option<&str>) -> io::Result<()> {
        let _lease = claim(&self.file)?;
        let root = self.file.parent().unwrap();
        let dest = if let Some(title) = name {
            self.destination(root, title)?
        } else if self.trash {
            self.destination(root, &self.title)?
        } else {
            self.file.with_extension("trash")
        };
        self.check()?;
        if dest == self.file {
            return Ok(());
        }
        if dest.try_exists()? {
            return Err(io::Error::other("error.file_exists"));
        }
        fs::rename(&self.file, dest)
    }
    pub fn purge(&self) -> io::Result<()> {
        if !self.trash {
            return Err(io::Error::other("error.trash_first"));
        }
        let _lease = claim(&self.file)?;
        self.check()?;
        fs::remove_file(&self.file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_names() {
        let root = Path::new(".");
        for n in ["Łąka o świcie", "Żółw 42", "CON", "Zamek - północ"] {
            assert_eq!(parse(&filename(root, 77, n)), Some((77, n.into(), false)));
        }
        for n in ["..", " ", "../test", "a:b", "a/b", "a\\b", "\n"] {
            assert!(!valid(n));
        }
    }
    #[test]
    fn new_world_uses_localized_names_and_increments_suffixes() {
        let root = std::env::temp_dir().join(format!("embervale-names-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for (input, default_name, expected) in [
            ("", "New World", "New World"),
            ("  ", "New World", "New World (1)"),
            ("", "New World", "New World (2)"),
            ("", "Nowy świat", "Nowy świat"),
            ("", "Nowy świat", "Nowy świat (1)"),
            (" Las ", "Nowy świat", "Las"),
            ("Las", "Nowy świat", "Las (1)"),
            ("Las (1)", "Nowy świat", "Las (2)"),
            ("Las (1)", "Nowy świat", "Las (3)"),
        ] {
            let (id, path, title) = new_world(&root, input, default_name).unwrap();
            assert_eq!(title, expected);
            assert_eq!(parse(&path), Some((id, title, false)));
            fs::File::create_new(path).unwrap();
        }
        let long = "Ł".repeat(MAX_NAME);
        fs::File::create_new(filename(&root, 10, &long)).unwrap();
        let (_, path, title) = new_world(&root, &long, "Nowy świat").unwrap();
        assert_eq!(title, format!("{} (1)", "Ł".repeat(MAX_NAME - 4)));
        assert!(parse(&path).is_some());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn library_roundtrip() {
        let root = std::env::temp_dir().join(format!("embervale-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for id in 1..=31 {
            fs::write(filename(&root, id, &format!("World {id}")), b"old").unwrap();
        }
        fs::write(root.join("world-1.bak"), b"safe").unwrap();
        let list = scan(&root).unwrap();
        assert_eq!(list.len(), 31);
        assert_eq!(new_world(&root, "Las", "Nowy świat").unwrap().0, 32);
        let e = &list[0];
        assert!(e.purge().is_err());
        e.change(Some("Łąka")).unwrap();
        assert!(list[1].change(Some("łąka")).is_err());
        assert_eq!(
            new_world(&root, "łąka", "Nowy świat").unwrap().2,
            "łąka (1)"
        );
        let current = || {
            scan(&root)
                .unwrap()
                .into_iter()
                .find(|e| e.title == "Łąka")
                .unwrap()
        };
        current().change(None).unwrap();
        assert!(current().trash);
        assert_eq!(new_world(&root, "Łąka", "Nowy świat").unwrap().2, "Łąka");
        current().change(None).unwrap();
        assert_eq!(fs::read(current().file).unwrap(), b"old");
        current().change(None).unwrap();
        let stale = current();
        fs::write(&stale.file, b"changed").unwrap();
        assert!(stale.purge().is_err());
        current().purge().unwrap();
        assert_eq!(scan(&root).unwrap().len(), 30);
        assert!(root.join("world-1.bak").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
