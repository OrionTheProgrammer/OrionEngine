use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct AssetId(u64);

impl AssetId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Handle<T> {
    id: AssetId,
    #[serde(skip)]
    marker: PhantomData<T>,
}

impl<T> Handle<T> {
    pub fn new(id: AssetId) -> Self {
        Self {
            id,
            marker: PhantomData,
        }
    }

    pub fn id(self) -> AssetId {
        self.id
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum AssetKind {
    Texture,
    Sound,
    Font,
    Config,
    Other(String),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct AssetRecord {
    pub id: AssetId,
    pub path: PathBuf,
    pub kind: AssetKind,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Texture;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Sound;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Font;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ConfigAsset;

#[derive(Clone, Debug, Default)]
pub struct AssetManager {
    next_id: u64,
    by_path: HashMap<PathBuf, AssetId>,
    records: HashMap<AssetId, AssetRecord>,
}

impl AssetManager {
    pub fn load<T>(&mut self, path: impl AsRef<Path>, kind: AssetKind) -> Handle<T> {
        let path = path.as_ref().to_path_buf();
        let id = if let Some(id) = self.by_path.get(&path).copied() {
            id
        } else {
            let id = AssetId(self.next_id);
            self.next_id += 1;
            self.by_path.insert(path.clone(), id);
            self.records.insert(id, AssetRecord { id, path, kind });
            id
        };

        Handle::new(id)
    }

    pub fn record(&self, id: AssetId) -> Option<&AssetRecord> {
        self.records.get(&id)
    }

    pub fn loaded_count(&self) -> usize {
        self.records.len()
    }

    pub fn records(&self) -> impl Iterator<Item = &AssetRecord> {
        self.records.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_handles_for_duplicate_paths() {
        let mut assets = AssetManager::default();
        let first: Handle<Texture> = assets.load("textures/player.png", AssetKind::Texture);
        let second: Handle<Texture> = assets.load("textures/player.png", AssetKind::Texture);

        assert_eq!(first.id(), second.id());
        assert_eq!(assets.loaded_count(), 1);
    }
}
