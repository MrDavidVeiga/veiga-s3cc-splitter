//! Shared The Sims 3 user-data directory discovery.
//! Keep all gameplay, package and thumbnail parsing in the existing stable modules.
use std::env;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn is_name(path: &Path, wanted: &str) -> bool {
    path.file_name()
        .map(|name| name.to_string_lossy().eq_ignore_ascii_case(wanted))
        .unwrap_or(false)
}

/// The Sims 3's user-data folder is localized (e.g. Os Sims 3, Los Sims 3,
/// Les Sims 3, Die Sims 3). Prefer game identity and actual TS3-only
/// subdirectories over an exhaustive, inevitably incomplete locale list.
fn sims3_folder_name(path: &Path) -> bool {
    path.file_name()
        .map(|name| {
            let name = name.to_string_lossy().to_lowercase();
            let normalized = name.replace('™', "").replace('®', "");
            normalized.trim_end().ends_with("sims 3")
        })
        .unwrap_or(false)
}

fn has_sims3_signature(root: &Path) -> bool {
    // The Sims 4 also contains Mods and saves; those alone are not enough
    // evidence for a TS3 profile. Library, SavedSims and DCCache are TS3.
    if ["SavedSims", "Library", "DCCache", "DCBackup", "InstalledWorlds"]
        .iter()
        .any(|part| root.join(part).is_dir()) {
        return true;
    }
    // A profile that currently contains only Save Games still identifies TS3
    // by its unique *.sims3 or *.sims3.backup directory naming convention.
    let Ok(entries) = std::fs::read_dir(root.join("Saves")) else { return false };
    entries.filter_map(Result::ok).any(|entry| {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        (name.ends_with(".sims3") || name.ends_with(".sims3.backup"))
            && entry.path().is_dir()
    })
}

fn is_game_root(path: &Path) -> bool {
    // A Sims 4 / Sims 2 profile is never selected, even if a user made a
    // custom 'Library' directory inside it.
    let conflicting_game = path.file_name().is_some_and(|name| {
        let lower = name.to_string_lossy().to_lowercase();
        lower.ends_with("sims 2") || lower.ends_with("sims 4")
    });
    !conflicting_game
        && path.parent().is_some_and(|parent| is_name(parent, "Electronic Arts"))
        && (sims3_folder_name(path) || has_sims3_signature(path))
}

/// A previously selected Mods/Packages folder, SavedSims .sim or Saves .sims3
/// directory can identify the containing game root in any language.
fn root_from_hint(hint: &Path) -> Option<PathBuf> {
    hint.ancestors()
        .find(|parent| is_game_root(parent))
        .map(Path::to_path_buf)
}

/// Inspect only direct children of Electronic Arts. This avoids a recursive
/// scan of Documents and does not assume that the game folder is in English.
fn add_roots_in_ea(ea_dir: &Path, add: &mut impl FnMut(PathBuf)) {
    // Preserve the existing English fallback and precedence.
    add(ea_dir.join("The Sims 3"));
    let Ok(entries) = std::fs::read_dir(ea_dir) else { return };
    let mut candidates: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && is_game_root(path))
        .collect();
    // Filesystem enumeration order varies. Keep ties deterministic.
    candidates.sort();
    for path in candidates {
        add(path);
    }
}

fn candidate_roots(documents: Option<PathBuf>, hint: Option<&str>) -> Vec<PathBuf> {
    let mut roots = Vec::<PathBuf>::new();
    let mut add = |path: PathBuf| {
        if !roots.contains(&path) {
            roots.push(path);
        }
    };
    if let Some(hint) = hint.filter(|value| !value.trim().is_empty()) {
        let path = PathBuf::from(hint);
        if let Some(root) = root_from_hint(&path) {
            add(root);
        }
        if is_name(&path, "Electronic Arts") {
            add_roots_in_ea(&path, &mut add);
        } else {
            add_roots_in_ea(&path.join("Electronic Arts"), &mut add);
        }
    }
    let mut documents_candidates = Vec::<PathBuf>::new();
    if let Some(path) = documents {
        documents_candidates.push(path);
    }
    if let Some(path) = env::var_os("XDG_DOCUMENTS_DIR") {
        documents_candidates.push(PathBuf::from(path));
    }
    for variable in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial", "USERPROFILE", "HOME"] {
        if let Some(root) = env::var_os(variable) {
            let home = PathBuf::from(root);
            documents_candidates.push(home.join("Documents"));
            documents_candidates.push(home.join("Documentos"));
        }
    }
    for documents in documents_candidates {
        // document_dir() is the authoritative OS Documents location;
        // OneDrive/Documentos fallbacks use the same localized discovery.
        if let Some(root) = root_from_hint(&documents) {
            add(root);
        }
        if is_name(&documents, "Electronic Arts") {
            add_roots_in_ea(&documents, &mut add);
        } else {
            add_roots_in_ea(&documents.join("Electronic Arts"), &mut add);
        }
    }
    roots
}

fn score_root(path: &Path) -> usize {
    if !path.is_dir() {
        return 0;
    }
    // A Sims 3 data folder may have only one of these directories initially.
    ["SavedSims", "Library", "Saves", "Mods", "Downloads", "DCCache", "DCBackup"]
        .iter()
        .filter(|part| path.join(part).is_dir())
        .count()
}

/// Prefer an explicit valid hint. Otherwise use the root with the most actual
/// Sims 3 user-data directories; do not silently display an empty library for
/// an invented Documents path.
fn choose_root(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter()
        .enumerate()
        .filter_map(|(index, path)| {
            let score = score_root(path);
            (score > 0).then_some((score, index, path))
        })
        .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)))
        .map(|(_, _, path)| path.clone())
}

pub fn resolve_root(app: &AppHandle, hint: Option<&str>) -> Result<PathBuf, String> {
    // A manually chosen game profile or Mods directory is authoritative.
    if let Some(chosen) = hint
        .filter(|value| !value.trim().is_empty())
        .and_then(|value| root_from_hint(Path::new(value)))
        .filter(|root| score_root(root) > 0)
    {
        return Ok(chosen);
    }
    let documents = app.path().document_dir().ok();
    let candidates = candidate_roots(documents, hint);
    choose_root(&candidates).ok_or_else(|| {
        format!(
            "SIMS3_ROOT_NOT_FOUND: Could not locate a The Sims 3 user-data folder (SavedSims, Library, Saves). Checked {} locations. Choose the actual game folder under Electronic Arts (e.g. The Sims 3 / Os Sims 3 / Los Sims 3 / Les Sims 3) or select your Mods folder in Standard.",
            candidates.len()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(name: &str) -> PathBuf {
        let path = env::temp_dir().join(format!("splitter-sims3-roots-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn selected_sim_and_mods_package_paths_resolve_to_same_root() {
        let root = PathBuf::from("Users").join("A").join("Documents").join("Electronic Arts").join("The Sims 3");
        assert_eq!(root_from_hint(&root.join("SavedSims").join("A.sim")), Some(root.clone()));
        assert_eq!(root_from_hint(&root.join("Mods").join("Packages").join("Hair.package")), Some(root));
    }

    #[test]
    fn one_drive_fallback_and_priority_use_existing_directories() {
        let parent = fixture("onedrive");
        let old = parent.join("old").join("Electronic Arts").join("The Sims 3");
        let newer = parent.join("OneDrive").join("Documents").join("Electronic Arts").join("The Sims 3");
        fs::create_dir_all(old.join("Library")).unwrap();
        fs::create_dir_all(newer.join("Saves")).unwrap();
        fs::create_dir_all(newer.join("SavedSims")).unwrap();
        assert_eq!(choose_root(&[old, newer.clone()]), Some(newer));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn nonexistent_game_root_does_not_look_like_an_empty_library() {
        let parent = fixture("not-found");
        assert!(choose_root(&[parent]).is_none());
    }

    #[test]
    fn localized_game_folders_are_discovered_without_renaming() {
        let parent = fixture("all-locales");
        let docs = parent.join("Documentos");
        for name in ["The Sims 3", "Os Sims 3", "Los Sims 3", "Les Sims 3", "Die Sims 3", "De Sims 3", "I Sims 3", "The Sims™ 3"] {
            let root = docs.join("Electronic Arts").join(name);
            fs::create_dir_all(root.join("Library")).unwrap();
            assert!(sims3_folder_name(&root), "{name}");
            assert_eq!(root_from_hint(&root.join("Library").join("Sim.package")), Some(root.clone()));
        }
        let candidates = candidate_roots(Some(docs.clone()), None);
        for name in ["Os Sims 3", "Los Sims 3", "Les Sims 3", "Die Sims 3", "The Sims™ 3"] {
            assert!(candidates.contains(&docs.join("Electronic Arts").join(name)), "{name} was not discovered");
        }
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn unknown_localized_folder_is_found_by_sims3_specific_structure() {
        let parent = fixture("structural-locale");
        let root = parent.join("Documents").join("Electronic Arts").join("模拟人生 3");
        fs::create_dir_all(root.join("SavedSims")).unwrap();
        fs::create_dir_all(root.join("Saves").join("SunsetValley.sims3")).unwrap();
        assert!(!sims3_folder_name(&root));
        let candidates = candidate_roots(Some(parent.join("Documents")), None);
        assert!(candidates.contains(&root));
        assert_eq!(choose_root(&candidates), Some(root.clone()));
        assert_eq!(root_from_hint(&root.join("Saves").join("SunsetValley.sims3")), Some(root));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn sims4_folders_and_unrelated_ea_games_are_not_mistaken_for_sims3() {
        let parent = fixture("no-sims4");
        let ea = parent.join("Documents").join("Electronic Arts");
        let sims4 = ea.join("The Sims 4");
        let other = ea.join("Some Other Game");
        fs::create_dir_all(sims4.join("Mods")).unwrap();
        fs::create_dir_all(sims4.join("Saves")).unwrap();
        fs::create_dir_all(other.join("Mods")).unwrap();
        assert!(!is_game_root(&sims4));
        assert!(!is_game_root(&other));
        assert_eq!(root_from_hint(&sims4.join("Mods").join("X.package")), None);
        let candidates = candidate_roots(Some(parent.join("Documents")), None);
        assert_eq!(choose_root(&candidates), None);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn save_only_unknown_locale_is_detected_from_sims3_save_folders() {
        let parent = fixture("save-only");
        let root = parent.join("Documents").join("Electronic Arts").join("我的游戏");
        fs::create_dir_all(root.join("Saves").join("SunsetValley.sims3.backup")).unwrap();
        let found = candidate_roots(Some(parent.join("Documents")), None);
        assert_eq!(choose_root(&found), Some(root.clone()));
        assert_eq!(root_from_hint(&root.join("Saves").join("SunsetValley.sims3.backup")), Some(root));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn onedrive_localized_root_and_explicit_hint_win_over_other_profiles() {
        let parent = fixture("onedrive-localized");
        let documents = parent.join("Documents");
        let standard = documents.join("Electronic Arts").join("The Sims 3");
        let localized = parent.join("OneDrive").join("Documentos").join("Electronic Arts").join("Os Sims 3");
        fs::create_dir_all(standard.join("Library")).unwrap();
        fs::create_dir_all(localized.join("SavedSims")).unwrap();
        fs::create_dir_all(localized.join("Library")).unwrap();
        let chosen = candidate_roots(Some(documents), Some(localized.join("Mods").join("Packages").to_string_lossy().as_ref()));
        assert_eq!(choose_root(&chosen), Some(localized.clone()));
        assert_eq!(root_from_hint(&localized.join("SavedSims").join("A.sim")), Some(localized));
        fs::remove_dir_all(parent).unwrap();
    }
}

