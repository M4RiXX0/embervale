use std::{
    fs, io,
    path::{Path, PathBuf},
    time::SystemTime,
};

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
    let title = if let Some(hex) = parts.next() {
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
        name
    } else {
        String::new()
    };
    Some((id, title, trash))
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
    crate::paths::data().join("saves-v12")
}
pub fn named(root: &Path, title: &str, old: Option<&Entry>) -> io::Result<(usize, PathBuf)> {
    let title = title.trim();
    if !valid(title) {
        return Err(io::Error::other("error.name"));
    }
    let list = scan(root)?;
    if list
        .iter()
        .any(|e| !e.trash && Some(e) != old && e.title.to_lowercase() == title.to_lowercase())
    {
        return Err(io::Error::other("error.duplicate"));
    }
    let id = if let Some(e) = old {
        e.id
    } else {
        list.iter()
            .map(|e| e.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| io::Error::other("error.id"))?
    };
    Ok((id, filename(root, id, title)))
}
impl Entry {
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
        let root = self.file.parent().unwrap();
        let dest = if let Some(title) = name {
            named(root, title, Some(self))?.1
        } else if self.trash {
            if !self.title.is_empty() {
                named(root, &self.title, Some(self))?;
            }
            self.file.with_extension("ron")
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
    fn library_roundtrip() {
        let root = std::env::temp_dir().join(format!("embervale-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        for id in 1..=31 {
            fs::write(root.join(format!("world-{id}.ron")), b"old").unwrap();
        }
        fs::write(root.join("world-1.bak"), b"safe").unwrap();
        let list = scan(&root).unwrap();
        assert_eq!(list.len(), 31);
        assert_eq!(named(&root, "Las", None).unwrap().0, 32);
        let e = &list[0];
        assert!(e.purge().is_err());
        e.change(Some("Łąka")).unwrap();
        assert!(named(&root, "łąka", None).is_err());
        let current = || {
            scan(&root)
                .unwrap()
                .into_iter()
                .find(|e| e.title == "Łąka")
                .unwrap()
        };
        current().change(None).unwrap();
        assert!(current().trash);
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
