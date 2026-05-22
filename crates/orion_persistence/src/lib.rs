use ron::ser::PrettyConfig;
use serde::{Serialize, de::DeserializeOwned};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("ron serialize error: {0}")]
    RonSerialize(#[from] ron::Error),
    #[error("ron deserialize error: {0}")]
    RonDeserialize(#[from] ron::error::SpannedError),
}

pub type Result<T> = std::result::Result<T, PersistenceError>;

pub fn to_json_pretty<T>(value: &T) -> Result<String>
where
    T: Serialize,
{
    serde_json::to_string_pretty(value).map_err(PersistenceError::from)
}

pub fn from_json<T>(source: &str) -> Result<T>
where
    T: DeserializeOwned,
{
    serde_json::from_str(source).map_err(PersistenceError::from)
}

pub fn to_ron_pretty<T>(value: &T) -> Result<String>
where
    T: Serialize,
{
    ron::ser::to_string_pretty(value, PrettyConfig::default()).map_err(PersistenceError::from)
}

pub fn from_ron<T>(source: &str) -> Result<T>
where
    T: DeserializeOwned,
{
    ron::de::from_str(source).map_err(PersistenceError::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct Settings {
        volume: f32,
        fullscreen: bool,
    }

    #[test]
    fn round_trips_json() {
        let settings = Settings {
            volume: 0.8,
            fullscreen: false,
        };

        let encoded = to_json_pretty(&settings).unwrap();
        let decoded: Settings = from_json(&encoded).unwrap();

        assert_eq!(decoded, settings);
    }

    #[test]
    fn round_trips_ron() {
        let settings = Settings {
            volume: 0.8,
            fullscreen: false,
        };

        let encoded = to_ron_pretty(&settings).unwrap();
        let decoded: Settings = from_ron(&encoded).unwrap();

        assert_eq!(decoded, settings);
    }
}
