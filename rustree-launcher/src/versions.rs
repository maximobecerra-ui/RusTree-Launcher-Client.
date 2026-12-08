use rustree_shared::{LauncherPaths, VersionCatalog};

pub fn load_catalog(paths: &LauncherPaths) -> Result<VersionCatalog, String> {
    VersionCatalog::load_or_create(&paths.versions_file)
}
