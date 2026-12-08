use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt, fs, path::Path};

pub const SUPPORTED_VERSION_IDS: &[&str] = &["1.20.1", "1.21", "26.2", "26.3", "26.4"];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GameVersion(String);

impl GameVersion {
    pub fn new(id: impl Into<String>) -> Result<Self, String> {
        let id = id.into();
        let valid = !id.is_empty()
            && id.len() <= 32
            && id.as_bytes().first().is_some_and(|byte| byte.is_ascii_digit())
            && id.as_bytes().last().is_some_and(|byte| byte.is_ascii_digit())
            && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.')
            && !id.contains("..");
        if !valid {
            return Err(format!("ID de versión no válido: {id}"));
        }
        Ok(Self(id))
    }

    pub fn id(&self) -> &str {
        &self.0
    }

    pub fn is_builtin(&self) -> bool {
        SUPPORTED_VERSION_IDS.contains(&self.0.as_str())
    }
}

impl fmt::Display for GameVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.id())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionProfile {
    pub version: GameVersion,
    pub profile_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionCatalog {
    pub versions: Vec<VersionProfile>,
}

impl VersionCatalog {
    pub fn builtins() -> Self {
        serde_json::from_str(include_str!("../versions.json"))
            .expect("bundled RusTree versions.json must remain valid")
    }

    /// Loads local additions/overrides while retaining all five built-in versions.
    /// The JSON file is created with the defaults on its first launcher start.
    pub fn load_or_create(path: &Path) -> Result<Self, String> {
        let defaults = Self::builtins();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| error.to_string())?;
            }
            defaults.save(path)?;
            return Ok(defaults);
        }

        let contents = fs::read_to_string(path).map_err(|error| error.to_string())?;
        let local: Self = serde_json::from_str(&contents)
            .map_err(|error| format!("No se pudo leer versions.json: {error}"))?;
        local.validate()?;

        let mut merged = defaults;
        for profile in local.versions {
            if let Some(existing) = merged
                .versions
                .iter_mut()
                .find(|current| current.version == profile.version)
            {
                *existing = profile;
            } else {
                merged.versions.push(profile);
            }
        }
        merged.versions.sort_by(|left, right| left.version.cmp(&right.version));
        merged.validate()?;
        Ok(merged)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        fs::write(path, format!("{json}\n")).map_err(|error| error.to_string())
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.versions.is_empty() {
            return Err("El catálogo de versiones no puede estar vacío.".into());
        }
        let mut seen = BTreeSet::new();
        for profile in &self.versions {
            GameVersion::new(profile.version.id().to_owned())?;
            if profile.profile_name.trim().is_empty() {
                return Err(format!("La versión {} necesita nombre de perfil.", profile.version));
            }
            if !seen.insert(profile.version.id()) {
                return Err(format!("La versión {} está duplicada.", profile.version));
            }
        }
        Ok(())
    }

    pub fn versions(&self) -> &[VersionProfile] {
        &self.versions
    }

    pub fn find(&self, id: &str) -> Option<&VersionProfile> {
        self.versions.iter().find(|profile| profile.version.id() == id)
    }
}
