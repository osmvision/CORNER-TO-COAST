//! The site's own scripts and pictures by content. Every address carries a print of the file
//! (`/js/home.js?v=…`), so a browser keeps a file for good and still gets the new one the day it
//! changes. Modules import each other by plain paths; the import map gives them the full address.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::OnceLock;

/// Folders whose files are imported by scripts, or drawn by them and changed together with them.
const DIRS: [&str; 4] = ["js", "pkg/snippets", "city", "atlas"];

static PRINTS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn walk(root: &Path, dir: &str, out: &mut BTreeMap<String, String>) {
    let Ok(list) = std::fs::read_dir(root.join(dir)) else {
        return;
    };
    for e in list.flatten() {
        let Ok(name) = e.file_name().into_string() else {
            continue;
        };
        let path = format!("{dir}/{name}");
        if e.path().is_dir() {
            walk(root, &path, out);
        } else if [".js", ".webp", ".json"].iter().any(|x| name.ends_with(x))
            && let Ok(bytes) = std::fs::read(e.path())
        {
            let mut h = DefaultHasher::new();
            bytes.hash(&mut h);
            out.insert(format!("/{path}"), format!("{:016x}", h.finish()));
        }
    }
}

/// Reads the prints of the site once, when the server starts. Never called while developing: files
/// change under a running server then, and must not be kept.
pub fn read(site: &Path) {
    let mut out = BTreeMap::new();
    for d in DIRS {
        walk(site, d, &mut out);
    }
    let _ = PRINTS.set(out);
}

/// Whether `query` names the file exactly as this server has it.
pub fn is_print(path: &str, query: Option<&str>) -> bool {
    let print = PRINTS.get().and_then(|p| p.get(path));
    print.is_some_and(|p| query.and_then(|q| q.strip_prefix("v=")) == Some(p))
}

/// The full address of a file of the site.
pub fn url(path: &str) -> String {
    match PRINTS.get().and_then(|p| p.get(path)) {
        Some(p) => format!("{path}?v={p}"),
        None => path.to_owned(),
    }
}

pub fn import_map() -> String {
    let mut map: BTreeMap<&str, String> = PRINTS
        .get()
        .into_iter()
        .flat_map(|p| p.keys())
        .map(|path| (path.as_str(), url(path)))
        .collect();
    map.insert("three", "/vendor/three/three.module.min.js".into());
    map.insert("three/addons/", "/vendor/three/addons/".into());
    serde_json::json!({ "imports": map }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_named_by_what_is_in_them() {
        let public = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public");
        read(&public);
        let home = url("/js/home.js");
        let print = home
            .strip_prefix("/js/home.js?")
            .expect("home.js has a print");
        assert!(is_print("/js/home.js", Some(print)));
        assert!(!is_print("/js/home.js", Some("v=0")));
        assert!(!is_print("/js/home.js", None));
        assert_eq!(url("/js/none.js"), "/js/none.js");
        let map = import_map();
        assert!(map.contains(&home) && map.contains("/city/dusk.webp?v="));
        for m in crate::MODULES {
            assert!(
                public.join(m.trim_start_matches('/')).is_file(),
                "{m} is named up front but does not exist"
            );
        }
    }
}
