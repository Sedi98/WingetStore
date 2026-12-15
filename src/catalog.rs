//! Popular apps shown before any search, read from `assets/catalog.json`.
//! Edit the JSON (no rebuild needed): `[{ "title": "...", "apps": [{ "name": "...", "id": "<winget id>", "description": "tooltip text" }] }]`.
use crate::assets;

pub struct App {
    pub name: String,
    pub id: String,
    pub description: String,
}

pub struct Category {
    pub title: String,
    pub apps: Vec<App>,
}

/// Compiled-in copy, used only when no `assets/catalog.json` is found on disk.
const EMBEDDED: &str = include_str!("../assets/catalog.json");

pub fn parse(json: &str) -> Result<Vec<Category>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let text = |x: &serde_json::Value| x.as_str().map(str::to_string);
    Ok(v.as_array()
        .ok_or("catalog.json must be an array")?
        .iter()
        .filter_map(|c| {
            let apps = c["apps"]
                .as_array()?
                .iter()
                .filter_map(|a| {
                    Some(App {
                        name: text(&a["name"])?,
                        id: text(&a["id"])?,
                        description: text(&a["description"]).unwrap_or_default(),
                    })
                })
                .collect();
            Some(Category {
                title: text(&c["title"])?,
                apps,
            })
        })
        .collect())
}

/// Load the catalog from disk; fall back to the embedded copy. Returns the categories and a warning if the disk file was invalid.
pub fn load() -> (Vec<Category>, Option<String>) {
    for path in assets::candidates("catalog.json") {
        if let Ok(text) = std::fs::read_to_string(&path) {
            return match parse(&text) {
                Ok(c) => (c, None),
                Err(e) => (
                    parse(EMBEDDED).unwrap_or_default(),
                    Some(format!("{}: {e}", path.display())),
                ),
            };
        }
    }
    (parse(EMBEDDED).unwrap_or_default(), None)
}

#[cfg(test)]
mod tests {
    #[test]
    fn embedded_catalog_is_valid() {
        let c = super::parse(super::EMBEDDED).unwrap();
        assert!(c.len() >= 6 && c.iter().all(|c| !c.apps.is_empty()));
    }
}
