//! Locating the editable `assets/` files that sit next to the executable (or in the working dir).
use std::path::PathBuf;

/// Candidate locations of `assets/<rel>`: up to four ancestors of the executable, then the working dir.
pub fn candidates(rel: &str) -> Vec<PathBuf> {
    let from_exe = std::env::current_exe().ok().into_iter().flat_map(|exe| {
        exe.ancestors()
            .skip(1)
            .take(4)
            .map(|d| d.join("assets").join(rel))
            .collect::<Vec<_>>()
    });
    from_exe
        .chain([PathBuf::from("assets").join(rel)])
        .collect()
}
