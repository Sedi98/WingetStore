//! winget wrappers. Parsers are pure; commands run with no console window.
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;

#[derive(Clone, Debug, PartialEq)]
pub struct Package {
    pub name: String,
    pub id: String,
    pub version: String,
}

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const COMMON: [&str; 2] = ["--disable-interactivity", "--accept-source-agreements"];

struct Output {
    ok: bool,
    text: String,
}

fn run(args: &[&str]) -> Result<Output, String> {
    let out = Command::new("winget")
        .args(args)
        .args(COMMON)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("cannot run winget: {e}"))?;
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok(Output {
        ok: out.status.success(),
        text,
    })
}

fn last_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .unwrap_or("winget failed")
        .to_string()
}

/// Parse the fixed-width table printed by `winget search`.
pub fn parse_search(text: &str) -> Vec<Package> {
    let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
    let Some(header) = lines
        .by_ref()
        .find(|l| l.starts_with("Name") && l.contains(" Id "))
    else {
        return Vec::new();
    };
    let col = |label: &str| header.find(label).map(|b| header[..b].chars().count());
    let (Some(id_col), Some(ver_col)) = (col(" Id").map(|c| c + 1), col(" Version").map(|c| c + 1))
    else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    lines
        .filter(|l| !l.starts_with("---") && !l.trim().is_empty())
        .filter_map(|l| {
            let chars: Vec<char> = l.chars().collect();
            if chars.len() <= id_col {
                return None;
            }
            let slice = |a: usize, b: usize| {
                chars[a.min(chars.len())..b.min(chars.len())]
                    .iter()
                    .collect::<String>()
                    .trim()
                    .to_string()
            };
            let id = slice(id_col, ver_col);
            let id = id.split_whitespace().next()?.to_string();
            if id.contains('…') || !seen.insert(id.clone()) {
                return None;
            }
            let version = slice(ver_col, ver_col + 16)
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            Some(Package {
                name: slice(0, id_col),
                id,
                version,
            })
        })
        .collect()
}

/// Parse `winget export` JSON into the set of installed package ids.
pub fn parse_export(json: &str) -> HashSet<String> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else {
        return HashSet::new();
    };
    v["Sources"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["Packages"].as_array().into_iter().flatten())
        .filter_map(|p| p["PackageIdentifier"].as_str().map(str::to_string))
        .collect()
}

pub fn search(query: &str) -> Result<Vec<Package>, String> {
    let out = run(&["search", query, "--count", "40"])?;
    Ok(parse_search(&out.text))
}

pub fn installed() -> Result<HashSet<String>, String> {
    let path = std::env::temp_dir().join("winget_store_installed.json");
    let _ = std::fs::remove_file(&path);
    // Exit code may be non-zero when some installed apps have no source; the file is still written.
    run(&["export", "-o", &path.to_string_lossy()])?;
    let json = std::fs::read_to_string(&path).map_err(|e| format!("export failed: {e}"))?;
    Ok(parse_export(&json))
}

pub fn install(id: &str) -> Result<(), String> {
    let out = run(&[
        "install",
        "--id",
        id,
        "-e",
        "--silent",
        "--accept-package-agreements",
    ])?;
    if out.ok {
        Ok(())
    } else {
        Err(last_line(&out.text))
    }
}

pub fn uninstall(id: &str) -> Result<(), String> {
    let out = run(&["uninstall", "--id", id, "-e", "--silent"])?;
    if out.ok {
        Ok(())
    } else {
        Err(last_line(&out.text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_table() {
        let t = include_str!("../tests/fixtures/search.txt");
        let p = parse_search(t);
        assert!(p.len() >= 5);
        assert_eq!(p[0].id, "Microsoft.VisualStudioCode");
        assert_eq!(p[0].name, "Microsoft Visual Studio Code");
        assert_eq!(p[1].id, "Alex313031.Codium");
        assert_eq!(p[1].version, "1.93.1.24277");
    }

    #[test]
    fn parses_export() {
        let j = r#"{"Sources":[{"Packages":[{"PackageIdentifier":"7zip.7zip"},{"PackageIdentifier":"Git.Git"}]}]}"#;
        assert!(parse_export(j).contains("7zip.7zip"));
        assert_eq!(parse_export("garbage").len(), 0);
    }

    #[test]
    fn no_results_is_empty() {
        assert!(parse_search("No package found matching input criteria.").is_empty());
    }
}
