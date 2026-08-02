use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum ModFileKind {
    StandardPak,
    LogicPak,
    Ue4ssAsset(String),
    Unknown,
}

pub fn classify_file(path: &Path, archive_root: &Path) -> ModFileKind {
    let rel = path.strip_prefix(archive_root).unwrap_or(path);
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let path_str = rel.to_string_lossy().to_lowercase();

    match ext {
        "pak" | "utoc" | "ucas" => {
            if path_str.contains("logicmods") || path_str.contains("logic_mod") {
                ModFileKind::LogicPak
            } else {
                ModFileKind::StandardPak
            }
        }
        "lua" | "dll" => ModFileKind::Ue4ssAsset(infer_ue4ss_mod_name(rel)),
        _ if path_str.contains("scripts") || path_str.contains("ue4ss") => {
            ModFileKind::Ue4ssAsset(infer_ue4ss_mod_name(rel))
        }
        _ => ModFileKind::Unknown,
    }
}

fn infer_ue4ss_mod_name(rel: &Path) -> String {
    rel.components()
        .next()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .unwrap_or_else(|| "UnknownMod".to_string())
}