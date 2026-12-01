use std::{
    io::{Error, ErrorKind},
    path::Path,
    sync::{Arc, RwLock},
};

use bevy::{
    app::{App, Plugin},
    asset::{
        AssetApp,
        io::{
            AssetReader, AssetReaderError, AssetSourceBuilder, ErasedAssetReader, PathStream,
            Reader, VecReader,
            memory::{Dir, MemoryAssetReader},
        },
    },
    prelude::Resource,
};
use rsource_ressources::maps::MapSource;

#[derive(Clone, Default, Resource)]
pub struct MapAssetSource {
    mounted: Arc<RwLock<Option<MountedSource>>>,
}

#[derive(Clone)]
struct MountedSource {
    source: MapSource,
    directory_index: Dir,
}

impl MapAssetSource {
    pub fn mount(&self, source: MapSource) -> anyhow::Result<()> {
        let directory_index = Dir::default();
        for path in source.resource_paths()? {
            directory_index.insert_asset(Path::new(&path), Vec::new());
        }
        let mounted = MountedSource {
            source,
            directory_index,
        };
        *self
            .mounted
            .write()
            .map_err(|_| anyhow::anyhow!("Map asset source lock was poisoned"))? = Some(mounted);
        Ok(())
    }

    pub fn clear(&self) -> anyhow::Result<()> {
        *self
            .mounted
            .write()
            .map_err(|_| anyhow::anyhow!("Map asset source lock was poisoned"))? = None;
        Ok(())
    }
}

#[derive(Default)]
pub struct MapAssetSourcePlugin {
    source: MapAssetSource,
}

impl Plugin for MapAssetSourcePlugin {
    fn build(&self, app: &mut App) {
        let mounted = Arc::clone(&self.source.mounted);
        app.register_asset_source(
            "map",
            AssetSourceBuilder::new(move || {
                Box::new(MapAssetReader {
                    mounted: Arc::clone(&mounted),
                }) as Box<dyn ErasedAssetReader>
            }),
        )
        .insert_resource(self.source.clone());
    }
}

struct MapAssetReader {
    mounted: Arc<RwLock<Option<MountedSource>>>,
}

impl MapAssetReader {
    fn mounted(&self, path: &Path) -> Result<MountedSource, AssetReaderError> {
        self.mounted
            .read()
            .map_err(|_| reader_io_error(path, "Map asset source lock was poisoned"))?
            .clone()
            .ok_or_else(|| AssetReaderError::NotFound(path.to_path_buf()))
    }
}

impl AssetReader for MapAssetReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let mounted = self.mounted(path)?;
        let path_text = path
            .to_str()
            .ok_or_else(|| reader_io_error(path, "Map resource path is not valid UTF-8"))?;
        let bytes = mounted.source.read_asset(path_text).map_err(|error| {
            reader_io_error(path, &format!("Cannot read map resource: {error:#}"))
        })?;
        Ok(VecReader::new(bytes))
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<VecReader, AssetReaderError> {
        Err(AssetReaderError::NotFound(path.with_extension("meta")))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        let mounted = self.mounted(path)?;
        AssetReader::read_directory(
            &MemoryAssetReader {
                root: mounted.directory_index,
            },
            path,
        )
        .await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        let mounted = self.mounted(path)?;
        AssetReader::is_directory(
            &MemoryAssetReader {
                root: mounted.directory_index,
            },
            path,
        )
        .await
    }
}

fn reader_io_error(path: &Path, message: &str) -> AssetReaderError {
    AssetReaderError::Io(Arc::new(Error::new(
        ErrorKind::InvalidData,
        format!("{}: {message}", path.display()),
    )))
}
