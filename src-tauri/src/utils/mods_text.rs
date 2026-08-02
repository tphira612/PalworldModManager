use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn read_mods_txt(path: &Path) -> HashMap<String, bool> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (name, val) = line.split_once(':')?;
            Some((name.trim().to_string(), val.trim() == "1"))
        })
        .collect()
}

pub fn write_mods_txt(path: &Path, entries: &HashMap<String, bool>) -> std::io::Result<()> {
    let content: String = entries
        .iter()
        .map(|(name, enabled)| format!("{} : {}\n", name, if *enabled { 1 } else { 0 }))
        .collect();
    fs::write(path, content)
}