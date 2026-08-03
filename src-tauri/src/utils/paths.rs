use std::path::{Path, PathBuf};

pub fn is_valid_palworld_root(path: &Path) -> bool {
    path.join("Pal/Binaries/Win64/Palworld-Win64-Shipping.exe").exists()
        || path.join("Pal/Content/Paks").exists()
}

pub struct GamePaths {
    pub root: PathBuf,
}

impl GamePaths {
    pub fn standard_mods(&self) -> PathBuf {
        self.root.join("Pal/Content/Paks/~mods")
    }
    pub fn logic_mods(&self) -> PathBuf {
        self.root.join("Pal/Content/Paks/LogicMods")
    }
    pub fn ue4ss_mods(&self, mod_name: &str) -> PathBuf {
        self.root.join("Pal/Binaries/Win64/ue4ss/Mods").join(mod_name)
    }
    pub fn mods_txt(&self) -> PathBuf {
        self.root.join("Pal/Binaries/Win64/ue4ss/Mods/mods.txt")
    }
}