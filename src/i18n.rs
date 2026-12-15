//! UI translations, read from `assets/locales/<code>.json` (flat `"key": "text"` maps).
//! All of them are also embedded in the exe (build.rs). Add a language = drop a new `<code>.json` there (needs `"_name"`); change a text = edit the JSON.
//! No rebuild and no code change. Missing keys fall back to `en-EN`, then to the key itself.
//! Catalog texts use the keys `cat.<category title>` and `desc.<winget id>`; absent ones show the English text from `catalog.json`.
use std::collections::HashMap;

use crate::assets;
use crate::settings;
use std::sync::Arc;

pub const DEFAULT: &str = "en-EN";
include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub struct Lang {
    pub code: String,
    pub name: String,
    texts: HashMap<String, String>,
}

#[derive(Clone)]
pub struct I18n {
    langs: Arc<Vec<Lang>>,
    current: usize,
}

fn parse(code: &str, json: &str) -> Option<Lang> {
    let map: HashMap<String, serde_json::Value> = serde_json::from_str(json).ok()?;
    let texts: HashMap<String, String> = map
        .into_iter()
        .filter_map(|(k, v)| Some((k, v.as_str()?.to_string())))
        .collect();
    let name = texts
        .get("_name")
        .cloned()
        .unwrap_or_else(|| code.to_string());
    Some(Lang {
        code: code.to_string(),
        name,
        texts,
    })
}

impl I18n {
    pub fn load() -> Self {
        // Built-in languages first; files next to the exe override them or add new ones.
        let mut langs: Vec<Lang> = EMBEDDED_LOCALES
            .iter()
            .filter_map(|(code, json)| parse(code, json))
            .collect();
        if let Some(dir) = assets::candidates("locales")
            .into_iter()
            .find(|d| d.is_dir())
        {
            let mut files: Vec<_> = std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .collect();
            files.sort();
            for p in &files {
                let code = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
                if let Some(l) = std::fs::read_to_string(p)
                    .ok()
                    .and_then(|t| parse(code, &t))
                {
                    match langs.iter().position(|x| x.code == l.code) {
                        Some(i) => langs[i] = l,
                        None => langs.push(l),
                    }
                }
            }
        }
        let saved = settings::read("language");
        let current = [saved.as_deref(), Some(DEFAULT)]
            .into_iter()
            .flatten()
            .find_map(|c| langs.iter().position(|l| l.code == c))
            .unwrap_or(0);
        Self {
            langs: Arc::new(langs),
            current,
        }
    }

    pub fn langs(&self) -> &[Lang] {
        &self.langs
    }

    pub fn current_code(&self) -> &str {
        &self.langs[self.current].code
    }

    /// Switch language and remember the choice for the next launch.
    pub fn select(&mut self, code: &str) {
        if let Some(i) = self.langs.iter().position(|l| l.code == code) {
            self.current = i;
            settings::write("language", code);
        }
    }

    fn lookup<'a>(&'a self, key: &str) -> Option<&'a str> {
        let by = |l: &'a Lang| l.texts.get(key).map(String::as_str);
        by(&self.langs[self.current])
            .or_else(|| self.langs.iter().find(|l| l.code == DEFAULT).and_then(by))
    }

    pub fn t(&self, key: &str) -> String {
        self.lookup(key).unwrap_or(key).to_string()
    }

    /// Translation of `key`, or `fallback` when no language defines it.
    pub fn t_or(&self, key: &str, fallback: &str) -> String {
        self.lookup(key).unwrap_or(fallback).to_string()
    }

    /// Translation with `{name}` placeholders replaced.
    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        args.iter()
            .fold(self.t(key), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
    }
}

#[cfg(test)]
fn embedded_default() -> &'static str {
    EMBEDDED_LOCALES
        .iter()
        .find(|(c, _)| *c == DEFAULT)
        .expect("en-EN.json is embedded")
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_files_cover_every_ui_key() {
        let base = parse(DEFAULT, embedded_default()).unwrap();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/locales");
        let mut codes = 0;
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            let code = p.file_stem().unwrap().to_str().unwrap().to_string();
            let l = parse(&code, &std::fs::read_to_string(&p).unwrap())
                .unwrap_or_else(|| panic!("{code}: invalid json"));
            for k in base
                .texts
                .keys()
                .filter(|k| !k.starts_with("cat.") && !k.starts_with("desc."))
            {
                assert!(l.texts.contains_key(k), "{code} is missing key {k}");
            }
            codes += 1;
        }
        assert!(codes >= 4);
    }

    #[test]
    fn placeholders_replaced() {
        let i = I18n {
            langs: Arc::new(vec![parse(DEFAULT, embedded_default()).unwrap()]),
            current: 0,
        };
        assert_eq!(
            i.tf("batch.progress", &[("done", "1"), ("total", "3")]),
            "1 of 3 completed"
        );
        assert_eq!(i.t("no.such.key"), "no.such.key");
    }
}
