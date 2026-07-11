//! Architecture tests — enforce the layered module structure of clikeyrs.
//!
//! Pipeline layering (an arrow means "may depend on"):
//!
//! ```text
//! ui ──▶ dictionary ──▶ parsers ──▶ core
//!                       formatters ─▶ core
//! ```
//!
//! These tests parse `use crate::...` / `crate::...` references and external
//! crate usage straight from the source tree, so they fail as soon as someone
//! introduces an edge that violates the architecture — no extra tooling needed.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Allowed internal dependencies per top-level module under `src/`.
/// A module may always depend on itself and on top-level items in `lib.rs`
/// (`crate::Error`, `crate::Result`), which are not module paths.
const ALLOWED_DEPS: &[(&str, &[&str])] = &[
    ("core", &[]),
    ("parsers", &["core"]),
    ("formatters", &["core"]),
    ("dictionary", &["core", "parsers"]),
    ("ui", &["core", "dictionary"]),
    ("config", &["core"]),
];

/// All top-level modules that participate in layering checks.
const MODULES: &[&str] = &[
    "core",
    "parsers",
    "formatters",
    "dictionary",
    "ui",
    "config",
];

/// External crates that must stay confined to specific modules.
/// (crate, modules allowed to use it — "lib.rs" and "main.rs" name root files)
const CONFINED_CRATES: &[(&str, &[&str])] = &[
    ("ratatui", &["ui"]),
    ("crossterm", &["ui"]),
    ("prettyplease", &["formatters"]),
    ("syn", &["parsers", "formatters", "lib.rs"]),
    ("quote", &["parsers", "formatters"]),
];

fn src_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("readable src dir") {
        let path = entry.expect("readable dir entry").path();
        if path.is_dir() {
            collect_rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The top-level module a file belongs to ("core", "ui", ...) or the file
/// name for crate-root files ("lib.rs", "main.rs").
fn owning_module(path: &Path) -> String {
    let rel = path.strip_prefix(src_dir()).expect("file under src/");
    let mut components = rel.components();
    let first = components
        .next()
        .expect("non-empty path")
        .as_os_str()
        .to_string_lossy()
        .to_string();
    if first.ends_with(".rs") && components.next().is_none() && !first.starts_with("main") {
        // top-level file: lib.rs, config.rs, main.rs
        match first.as_str() {
            "config.rs" => "config".to_string(),
            other => other.to_string(),
        }
    } else {
        first
    }
}

/// Strip `//` line comments and `/* */` block comments so that references in
/// docs don't produce false positives.
fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
        } else if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i += 2.min(bytes.len().saturating_sub(i));
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn is_ident_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Whether `source` references `ident` as a path segment or `use` target
/// (word-boundary match, so `syn` doesn't match `sync`).
fn references_ident(source: &str, ident: &str) -> bool {
    let bytes = source.as_bytes();
    let needle = ident.as_bytes();
    let mut start = 0;
    while let Some(pos) = source[start..].find(ident) {
        let abs = start + pos;
        let before_ok = abs == 0 || !is_ident_char(bytes[abs - 1]);
        let after = abs + needle.len();
        let after_ok = after >= bytes.len() || !is_ident_char(bytes[after]);
        if before_ok && after_ok {
            // Must look like a crate/path usage, not an arbitrary word.
            let is_path = bytes.get(after) == Some(&b':') // `ident::...`
                || source[..abs].trim_end().ends_with("use")
                || source[..abs].trim_end().ends_with("extern crate");
            if is_path {
                return true;
            }
        }
        start = abs + needle.len();
    }
    false
}

/// Internal modules referenced via `crate::<module>` in the given source.
fn internal_refs(source: &str) -> Vec<&'static str> {
    MODULES
        .iter()
        .filter(|m| {
            let pattern = format!("crate::{}", m);
            source.match_indices(&pattern).any(|(pos, s)| {
                match source.as_bytes().get(pos + s.len()) {
                    Some(&next) => !is_ident_char(next),
                    None => true,
                }
            })
        })
        .copied()
        .collect()
}

fn sources_by_module() -> BTreeMap<String, Vec<(PathBuf, String)>> {
    let mut files = Vec::new();
    collect_rust_files(&src_dir(), &mut files);
    let mut by_module: BTreeMap<String, Vec<(PathBuf, String)>> = BTreeMap::new();
    for path in files {
        let source = strip_comments(&fs::read_to_string(&path).expect("readable source file"));
        by_module
            .entry(owning_module(&path))
            .or_default()
            .push((path, source));
    }
    by_module
}

#[test]
fn layering_is_respected() {
    let by_module = sources_by_module();
    let allowed: BTreeMap<&str, &[&str]> = ALLOWED_DEPS.iter().copied().collect();
    let mut violations = Vec::new();

    for (module, files) in &by_module {
        let Some(allowed_deps) = allowed.get(module.as_str()) else {
            continue; // lib.rs / main.rs may use everything
        };
        for (path, source) in files {
            for dep in internal_refs(source) {
                if dep != module && !allowed_deps.contains(&dep) {
                    violations.push(format!(
                        "{} (module `{}`) depends on `crate::{}` — allowed: {:?}",
                        path.display(),
                        module,
                        dep,
                        allowed_deps
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "architecture layering violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn external_crates_stay_confined() {
    let by_module = sources_by_module();
    let mut violations = Vec::new();

    for (module, files) in &by_module {
        if module == "main.rs" {
            continue; // the binary entrypoint wires everything together
        }
        for (krate, allowed_modules) in CONFINED_CRATES {
            if allowed_modules.contains(&module.as_str()) {
                continue;
            }
            for (path, source) in files {
                if references_ident(source, krate) {
                    violations.push(format!(
                        "{} (module `{}`) uses `{}`, which is confined to {:?}",
                        path.display(),
                        module,
                        krate,
                        allowed_modules
                    ));
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "external crate confinement violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn core_has_no_internal_dependencies() {
    let by_module = sources_by_module();
    let core_files = by_module.get("core").expect("src/core exists");
    for (path, source) in core_files {
        let refs = internal_refs(source);
        let bad: Vec<_> = refs.iter().filter(|r| **r != "core").collect();
        assert!(
            bad.is_empty(),
            "{} references {:?} — `core` must not depend on other modules",
            path.display(),
            bad
        );
    }
}
