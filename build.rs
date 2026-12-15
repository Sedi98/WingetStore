//! Embeds every `assets/locales/*.json` into the executable (generates `EMBEDDED_LOCALES`).
use std::{env, fs, path::PathBuf};

fn main() {
    embed_icon();
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(&dir)
        .expect("assets/locales exists")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let mut out = String::from("pub const EMBEDDED_LOCALES: &[(&str, &str)] = &[\n");
    for p in files {
        let code = p.file_stem().unwrap().to_str().unwrap();
        out += &format!(
            "    ({code:?}, include_str!({:?})),\n",
            p.display().to_string()
        );
    }
    out += "];\n";
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("locales.rs"),
        out,
    )
    .unwrap();
}

/// Gives the .exe its icon (Explorer, taskbar, Alt-Tab).
#[cfg(windows)]
fn embed_icon() {
    println!("cargo:rerun-if-changed=assets/icon/app.ico");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon/app.ico");
    res.compile().expect("embed icon");
}

#[cfg(not(windows))]
fn embed_icon() {}
