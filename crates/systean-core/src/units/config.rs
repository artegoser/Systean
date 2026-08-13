use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UnitsConfig {
    pub meta: Option<MetaConfig>,
    #[serde(default)]
    pub units: Vec<UnitConfig>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct MetaConfig {
    pub description: Option<String>,
    pub version: Option<String>,
}

/// Human/API aliases and surface spellings only. Dimension and exact scale are owned by
/// `language/typed/units.semsys` as of Phase 18.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct UnitConfig {
    pub id: String,
    pub symbol: String,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitsConfigError {
    Toml(String),
    Invalid(String),
}

impl UnitsConfig {
    pub fn from_toml(source: &str) -> Result<Self, UnitsConfigError> {
        let config: Self = toml::from_str(source)
            .map_err(|error| UnitsConfigError::Toml(error.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), UnitsConfigError> {
        let mut ids = BTreeSet::new();
        let mut symbols = BTreeSet::new();
        let mut spoken = BTreeSet::new();
        let mut lookup_names = BTreeMap::<String, usize>::new();
        for (unit_index, unit) in self.units.iter().enumerate() {
            let normalized_id = unit.id.to_lowercase();
            let normalized_spoken = unit.spoken.to_lowercase();
            if !ids.insert(normalized_id.clone()) {
                return Err(UnitsConfigError::Invalid(format!("duplicate unit id `{}`", unit.id)));
            }
            if !symbols.insert(unit.symbol.to_lowercase()) {
                return Err(UnitsConfigError::Invalid(format!(
                    "duplicate unit symbol `{}`",
                    unit.symbol
                )));
            }
            if !spoken.insert(normalized_spoken.clone()) {
                return Err(UnitsConfigError::Invalid(format!(
                    "duplicate spoken unit form `{}`",
                    unit.spoken
                )));
            }
            for normalized in [normalized_id, normalized_spoken] {
                if let Some(previous_index) = lookup_names.get(&normalized).copied() {
                    if previous_index != unit_index {
                        let previous = &self.units[previous_index];
                        return Err(UnitsConfigError::Invalid(format!(
                            "unit lookup name `{normalized}` collides between unit `{}` and unit `{}`",
                            previous.id, unit.id,
                        )));
                    }
                } else {
                    lookup_names.insert(normalized, unit_index);
                }
            }
        }
        Ok(())
    }
}

impl std::fmt::Display for UnitsConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Toml(message) => write!(f, "units config TOML: {message}"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for UnitsConfigError {}
