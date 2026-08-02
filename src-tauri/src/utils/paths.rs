use std::path::Path;

pub fn is_valid_palworld_root(path: &Path) -> bool {
    path.join("Pal/Binaries/Win64/Palworld-Win64-Shipping.exe").exists()
        || path.join("Pal/Content/Paks").exists()
}