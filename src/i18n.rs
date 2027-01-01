//! UI text is resolved at the presentation boundary. Catalogs are loaded only
//! at startup or on explicit selection; the installed files may override defaults.
use crate::paths;
use bevy::prelude::*;
use std::{collections::BTreeMap, io};

type Catalog = BTreeMap<String, String>;
const FILE: &str = "language.ron";
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Pl,
    En,
}
impl Language {
    fn bundled(self) -> &'static str {
        match self {
            Self::Pl => include_str!("../assets/i18n/pl.ron"),
            Self::En => include_str!("../assets/i18n/en.ron"),
        }
    }
    fn file(self) -> &'static str {
        match self {
            Self::Pl => "pl.ron",
            Self::En => "en.ron",
        }
    }
}

/// The same set of named arguments must be available in both languages.
fn fields(mut text: &str) -> Option<Vec<&str>> {
    let mut result = Vec::new();
    while let Some((before, tail)) = text.split_once('{') {
        let (key, rest) = tail.split_once('}')?;
        if before.contains('}')
            || key.is_empty()
            || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return None;
        }
        result.push(key);
        text = rest;
    }
    result.sort_unstable();
    (!text.contains('}')).then_some(result)
}
#[derive(Resource, Clone)]
pub struct Locale {
    pub language: Language,
    strings: Catalog,
}
impl Locale {
    pub fn load() -> Self {
        let language = crate::paths::read_config(paths::data().join(FILE))
            .ok()
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default();
        Self::read(language)
    }
    pub(crate) fn cached(language: Language) -> Self {
        use std::sync::OnceLock;
        static CATALOGS: [OnceLock<Locale>; 2] = [const { OnceLock::new() }; 2];
        CATALOGS[language as usize]
            .get_or_init(|| Self::read(language))
            .clone()
    }
    pub(crate) fn read(language: Language) -> Self {
        let path = paths::assets().join("i18n").join(language.file());
        let mut locale = Self::bundled(language);
        match crate::paths::read_config(&path)
            .and_then(|s| locale.overlay(&s).map_err(io::Error::other))
        {
            Ok(()) => {}
            Err(e) => warn!("{}: {e}; using bundled translations", path.display()),
        }
        locale
    }
    fn bundled(language: Language) -> Self {
        Self {
            language,
            strings: ron::from_str(language.bundled()).expect("invalid bundled translations"),
        }
    }
    fn overlay(&mut self, source: &str) -> Result<(), ron::error::SpannedError> {
        let overrides: Catalog = ron::from_str(source)?;
        for (key, value) in overrides {
            if let Some(base) = self.strings.get_mut(&key) {
                if !value.trim().is_empty() && fields(&value) == fields(base) {
                    *base = value;
                } else {
                    warn!("Invalid translation: {key}");
                }
            }
        }
        Ok(())
    }
    pub fn world_title(&self, id: usize, title: &str) -> String {
        if title.is_empty() {
            self.format("world.default_name", &[("id", &id)])
        } else {
            title.to_owned()
        }
    }
    pub fn select(&mut self, language: Language) -> io::Result<()> {
        paths::settings(FILE, ron::to_string(&language).map_err(io::Error::other)?)?;
        *self = Self::read(language);
        Ok(())
    }
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings.get(key).map_or_else(
            || {
                debug_assert!(false, "unknown translation: {key}");
                key
            },
            String::as_str,
        )
    }
    pub fn decimal(&self, value: f32, places: usize) -> String {
        let n = format!("{value:.places$}");
        match self.language {
            Language::Pl => n.replace('.', ","),
            Language::En => n,
        }
    }

    pub fn attack_summary(&self, attack: crate::game::Attack) -> String {
        self.format(
            "tool.summary",
            &[
                ("damage", &attack.damage),
                ("time", &self.decimal(attack.seconds, 2)),
            ],
        )
    }

    /// Interpolate only the template, never text inserted by a player.
    pub fn format(&self, key: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
        use std::fmt::Write;
        let mut text = self.text(key);
        let mut out = String::with_capacity(text.len());
        while let Some((prefix, tail)) = text.split_once('{') {
            let Some((field, rest)) = tail.split_once('}') else {
                break;
            };
            out.push_str(prefix);
            if let Some((_, value)) = args.iter().find(|(k, _)| *k == field) {
                write!(out, "{value}").unwrap();
            } else {
                debug_assert!(false, "missing {field} in {key}");
                out.push_str(field);
            }
            text = rest;
        }
        out.push_str(text);
        out
    }
}

impl Default for Locale {
    fn default() -> Self {
        Self::bundled(Language::default())
    }
}

/// Gameplay emits message IDs and data; only views need access to the catalog.
#[derive(Default, Clone, Debug, PartialEq)]
pub enum Message {
    #[default]
    Empty,
    Key(&'static str),
    Text(String),
    ReadError(String),
    FileError(String),
    Reward {
        what: &'static str,
        amount: u32,
        level: Option<u32>,
    },
}
impl From<&'static str> for Message {
    fn from(key: &'static str) -> Self {
        Self::Key(key)
    }
}
impl From<String> for Message {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}
impl Message {
    pub fn clear(&mut self) {
        *self = Self::Empty;
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
    pub fn render(&self, locale: &Locale) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Key(k) => locale.text(k).to_owned(),
            Self::Text(s) => s.clone(),
            Self::ReadError(e) => locale.format("world.read_error", &[("e", e)]),
            Self::FileError(e) => locale.strings.get(e).unwrap_or(e).clone(),
            Self::Reward {
                amount,
                level: Some(level),
                ..
            } => locale.format("reward.level", &[("level", level), ("amount", amount)]),
            Self::Reward { amount, what, .. } => locale.format(
                "reward.gain",
                &[("what", &locale.text(what)), ("amount", amount)],
            ),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_changes_labels_not_user_data() {
        use crate::controls::{CommandKey, Controls};
        let keys = Controls::default();
        for (lang, world, space) in [
            (Language::Pl, "Świat 1", "Spacja"),
            (Language::En, "World 1", "Space"),
        ] {
            let locale = Locale::bundled(lang);
            assert_eq!(locale.world_title(1, ""), world);
            assert_eq!(locale.world_title(1, "Świat 1"), "Świat 1");
            assert_eq!(keys.label(CommandKey::Jump, &locale), space);
            assert_eq!(
                ron::from_str::<Language>(&ron::to_string(&lang).unwrap()).unwrap(),
                lang
            );
        }
    }
    #[test]
    fn catalogs_match() {
        let pl = Locale::bundled(Language::Pl);
        let en = Locale::bundled(Language::En);
        assert!(pl.strings.keys().eq(en.strings.keys()));
        for (key, value) in &pl.strings {
            let other = en.text(key);
            assert!(
                !value.trim().is_empty() && !other.trim().is_empty(),
                "{key}"
            );
            assert!(fields(value).is_some(), "{key}");
            assert_eq!(fields(value), fields(other), "{key}");
        }
    }
    #[test]
    fn overrides_are_validated_and_arguments_are_not_templates() {
        let mut en = Locale::bundled(Language::En);
        assert!(en.overlay("bad!").is_err());
        en.overlay(
            r#"{"hud.level":"", "world.loading":"{oops}", "reward.gain":"{amount}: {what}"}"#,
        )
        .unwrap();
        assert_eq!(en.text("hud.level"), "LVL");
        assert_eq!(
            en.format("world.loading", &[("world", &"{world}")]),
            "Loading: {world}"
        );
        assert_eq!(
            en.format("reward.gain", &[("what", &"{amount}"), ("amount", &5)]),
            "5: {amount}"
        );
    }
}
