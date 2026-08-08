use std::fs;
use std::path::Path;

pub struct ScannedPak {
    pub file_stem: String,
    pub mod_id: Option<u64>,
}

/// Lists .pak files in a mods folder. If the filename (minus extension)
/// parses as a number, it's treated as a Nexus mod_id for manifest matching.
pub fn scan_pak_dir(dir: &Path) -> Vec<ScannedPak> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else { return out };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("pak") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let mod_id = stem.parse::<u64>().ok();
                out.push(ScannedPak { file_stem: stem.to_string(), mod_id });
            }
        }
    }
    out
}

/// Lists subfolder names in the UE4SS Mods directory — each folder is one mod.
pub fn scan_ue4ss_dir(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else { return out };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                out.push(name.to_string());
            }
        }
    }
    out
}