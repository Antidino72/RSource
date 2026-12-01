use std::{
    collections::{HashMap, HashSet},
    fs,
    io::{Cursor, Read},
    path::{Component, Path, PathBuf},
    sync::{Arc, Mutex},
};

use anyhow::{Context, bail};
use serde::Deserialize;
use zip::ZipArchive;

const MAP_DOCUMENT_PATH: &str = "map.json";
const MAX_ARCHIVE_ENTRY_SIZE: u64 = 512 * 1024 * 1024;
const MAX_ARCHIVE_TOTAL_SIZE: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct MapDocument {
    pub metadata: MapMetadata,
    pub objects: Vec<MapObject>,
}

#[derive(Clone, Debug, Deserialize, serde::Serialize, PartialEq)]
pub struct MapMetadata {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct MapObject {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: ObjectKind,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub prefab: Option<String>,
    #[serde(default)]
    pub light: Option<LightData>,
    pub transform: MapTransform,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ObjectKind {
    Model,
    Prefab,
    Light,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct MapTransform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LightData {
    pub kind: String,
    pub color: [f32; 3],
    pub intensity: f32,
    pub range: f32,
}

#[derive(Clone)]
pub enum MapSource {
    Directory { map_path: PathBuf, root: PathBuf },
    Archive(MapArchive),
}

#[derive(Clone)]
pub struct MapArchive {
    path: PathBuf,
    archive: Arc<Mutex<ZipArchive<Cursor<Arc<[u8]>>>>>,
    entries: Arc<HashMap<String, u64>>,
}

impl MapSource {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let map_path = path.as_ref().to_path_buf();
        match map_path
            .extension()
            .and_then(|extension| extension.to_str())
        {
            Some("rsmap") => {
                let root = map_path
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                    .unwrap_or_else(|| Path::new("."))
                    .canonicalize()
                    .with_context(|| {
                        format!("Cannot resolve map directory for {}", map_path.display())
                    })?;
                Ok(Self::Directory { map_path, root })
            }
            Some("rscmap") => Ok(Self::Archive(MapArchive::open(map_path)?)),
            extension => bail!(
                "Unsupported map extension {:?} for {} (expected .rsmap or .rscmap)",
                extension,
                map_path.display()
            ),
        }
    }

    pub fn load_map(&self) -> anyhow::Result<MapDocument> {
        let bytes = match self {
            Self::Directory { map_path, .. } => fs::read(map_path)
                .with_context(|| format!("Cannot read map file {}", map_path.display()))?,
            Self::Archive(archive) => archive.read_entry(MAP_DOCUMENT_PATH)?,
        };
        parse_document(&bytes, &self.description())
    }

    pub fn load_prefab(&self, path: &str) -> anyhow::Result<MapDocument> {
        let path = validate_resource_path(path)?;
        let bytes = self.read_resource(&path)?;
        parse_document(&bytes, &format!("prefab {path} in {}", self.description()))
    }

    pub fn read_resource(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        let path = validate_resource_path(path)?;
        match self {
            Self::Directory { root, .. } => {
                let candidate = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
                let canonical = candidate.canonicalize().with_context(|| {
                    format!("Resource {path:?} is missing from {}", root.display())
                })?;
                if !canonical.starts_with(root) {
                    bail!(
                        "Resource path {path:?} resolves outside map directory {}",
                        root.display()
                    );
                }
                fs::read(&canonical).with_context(|| format!("Cannot read map resource {path:?}"))
            }
            Self::Archive(archive) => archive.read_entry(&path),
        }
    }

    pub fn read_asset(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        let path = normalize_asset_path(path)?;
        self.read_resource(&path)
    }

    pub fn ensure_resource(&self, path: &str) -> anyhow::Result<()> {
        let path = validate_resource_path(path)?;
        match self {
            Self::Directory { root, .. } => {
                let candidate = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
                let canonical = candidate.canonicalize().with_context(|| {
                    format!("Resource {path:?} is missing from {}", root.display())
                })?;
                if !canonical.starts_with(root) {
                    bail!(
                        "Resource path {path:?} resolves outside map directory {}",
                        root.display()
                    );
                }
                if !canonical.is_file() {
                    bail!("Map resource {path:?} is not a file");
                }
                Ok(())
            }
            Self::Archive(archive) => archive.ensure_entry(&path),
        }
    }

    pub fn description(&self) -> String {
        match self {
            Self::Directory { map_path, .. } => map_path.display().to_string(),
            Self::Archive(archive) => archive.path.display().to_string(),
        }
    }

    pub fn archive(&self) -> Option<&MapArchive> {
        match self {
            Self::Archive(archive) => Some(archive),
            Self::Directory { .. } => None,
        }
    }

    pub fn resource_paths(&self) -> anyhow::Result<Vec<String>> {
        match self {
            Self::Archive(archive) => Ok(archive.resource_paths().map(str::to_owned).collect()),
            Self::Directory { root, .. } => {
                let mut pending = vec![root.clone()];
                let mut resources = Vec::new();
                while let Some(directory) = pending.pop() {
                    for entry in fs::read_dir(&directory).with_context(|| {
                        format!("Cannot list map directory {}", directory.display())
                    })? {
                        let entry = entry.with_context(|| {
                            format!("Cannot inspect map directory {}", directory.display())
                        })?;
                        let file_type = entry.file_type().with_context(|| {
                            format!("Cannot inspect map resource {}", entry.path().display())
                        })?;
                        if file_type.is_symlink() {
                            continue;
                        }
                        if file_type.is_dir() {
                            pending.push(entry.path());
                        } else if file_type.is_file() {
                            let relative = entry.path().strip_prefix(root)?.to_path_buf();
                            let relative = relative
                                .to_str()
                                .context("Map resource path is not valid UTF-8")?
                                .replace(std::path::MAIN_SEPARATOR, "/");
                            validate_resource_path(&relative)?;
                            resources.push(relative);
                        }
                    }
                }
                Ok(resources)
            }
        }
    }
}

impl MapArchive {
    pub fn open(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let bytes = fs::read(&path)
            .with_context(|| format!("Cannot read map archive {}", path.display()))?;
        Self::from_bytes(path, bytes)
    }

    pub fn from_bytes(path: PathBuf, bytes: Vec<u8>) -> anyhow::Result<Self> {
        let bytes: Arc<[u8]> = bytes.into();
        let mut archive = ZipArchive::new(Cursor::new(Arc::clone(&bytes)))
            .with_context(|| format!("Invalid ZIP archive {}", path.display()))?;
        let mut entries = HashMap::with_capacity(archive.len());
        let mut total_size = 0u64;

        for index in 0..archive.len() {
            let entry = archive.by_index(index).with_context(|| {
                format!("Cannot inspect ZIP entry {index} in {}", path.display())
            })?;
            let raw_name = entry
                .name()
                .with_context(|| {
                    format!("Invalid entry name at index {index} in {}", path.display())
                })?
                .into_owned();
            let normalized = validate_archive_entry(&raw_name)?;
            if entry.is_dir() {
                continue;
            }

            let size = entry.size();
            if size > MAX_ARCHIVE_ENTRY_SIZE {
                bail!("ZIP entry {raw_name:?} exceeds the 512 MiB resource limit");
            }
            total_size = total_size
                .checked_add(size)
                .context("ZIP archive uncompressed size overflow")?;
            if total_size > MAX_ARCHIVE_TOTAL_SIZE {
                bail!("ZIP archive exceeds the 2 GiB total uncompressed resource limit");
            }
            if entries.insert(normalized.clone(), size).is_some() {
                bail!("ZIP archive contains duplicate resource path {normalized:?}");
            }
        }

        if !entries.contains_key(MAP_DOCUMENT_PATH) {
            bail!(
                "Map archive {} does not contain {MAP_DOCUMENT_PATH}",
                path.display()
            );
        }

        Ok(Self {
            path,
            archive: Arc::new(Mutex::new(archive)),
            entries: Arc::new(entries),
        })
    }

    pub fn read_entry(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        let normalized = validate_resource_path(path)?;
        let expected_size = *self.entries.get(&normalized).with_context(|| {
            format!(
                "Resource {normalized:?} is missing from {}",
                self.path.display()
            )
        })?;
        let mut archive = self
            .archive
            .lock()
            .map_err(|_| anyhow::anyhow!("ZIP archive reader lock was poisoned"))?;
        let entry = archive
            .by_name(&normalized)
            .with_context(|| format!("Cannot open {normalized:?} in {}", self.path.display()))?;
        let mut contents = Vec::with_capacity(expected_size.min(16 * 1024 * 1024) as usize);
        entry
            .take(expected_size.saturating_add(1))
            .read_to_end(&mut contents)
            .with_context(|| {
                format!(
                    "Corrupt ZIP resource {normalized:?} in {}",
                    self.path.display()
                )
            })?;
        if contents.len() as u64 != expected_size {
            bail!(
                "ZIP resource {normalized:?} in {} has an unexpected uncompressed size",
                self.path.display()
            );
        }
        Ok(contents)
    }

    pub fn ensure_entry(&self, path: &str) -> anyhow::Result<()> {
        let normalized = validate_resource_path(path)?;
        if self.entries.contains_key(&normalized) {
            Ok(())
        } else {
            bail!(
                "Resource {normalized:?} is missing from {}",
                self.path.display()
            )
        }
    }

    pub fn resource_paths(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub fn directory_entries(&self, path: &Path) -> Vec<PathBuf> {
        let prefix = path.to_string_lossy().replace('\\', "/");
        let prefix = if prefix.is_empty() || prefix == "." {
            String::new()
        } else {
            format!("{}/", prefix.trim_end_matches('/'))
        };
        let mut children = HashSet::new();
        for entry in self.entries.keys() {
            let Some(remainder) = entry.strip_prefix(&prefix) else {
                continue;
            };
            if let Some((child, _)) = remainder.split_once('/') {
                children.insert(PathBuf::from(&prefix).join(child));
            } else if !remainder.is_empty() {
                children.insert(PathBuf::from(&prefix).join(remainder));
            }
        }
        children.into_iter().collect()
    }

    pub fn contains_directory(&self, path: &Path) -> bool {
        !self.directory_entries(path).is_empty()
    }
}

fn parse_document(bytes: &[u8], description: &str) -> anyhow::Result<MapDocument> {
    let document: MapDocument = serde_json::from_slice(bytes)
        .with_context(|| format!("Invalid JSON map document in {description}"))?;
    for (index, object) in document.objects.iter().enumerate() {
        validate_object(object, index, description)?;
    }
    Ok(document)
}

fn validate_object(object: &MapObject, index: usize, description: &str) -> anyhow::Result<()> {
    let field = match object.kind {
        ObjectKind::Model => object.model.as_deref(),
        ObjectKind::Prefab => object.prefab.as_deref(),
        ObjectKind::Light => None,
    };
    if matches!(object.kind, ObjectKind::Model | ObjectKind::Prefab) && field.is_none() {
        bail!(
            "Object {:?} at index {index} in {description} is missing its {} reference",
            object.id,
            if object.kind == ObjectKind::Model {
                "model"
            } else {
                "prefab"
            }
        );
    }
    if let Some(path) = field {
        validate_resource_path(path).with_context(|| {
            format!(
                "Invalid resource reference on object {:?} at index {index} in {description}",
                object.id
            )
        })?;
    }
    if object.kind == ObjectKind::Light && object.light.is_none() {
        bail!(
            "Light object {:?} at index {index} in {description} is missing its light data",
            object.id
        );
    }
    for value in object
        .transform
        .position
        .iter()
        .chain(object.transform.rotation.iter())
        .chain(object.transform.scale.iter())
    {
        if !value.is_finite() {
            bail!(
                "Object {:?} at index {index} in {description} has a non-finite transform",
                object.id
            );
        }
    }
    if let Some(light) = &object.light {
        if !light.intensity.is_finite()
            || !light.range.is_finite()
            || light.range <= 0.0
            || light.color.iter().any(|channel| !channel.is_finite())
        {
            bail!(
                "Light object {:?} at index {index} in {description} has invalid light values",
                object.id
            );
        }
    }
    Ok(())
}

pub fn validate_resource_path(path: &str) -> anyhow::Result<String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\\')
        || path.contains(':')
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|component| component.is_empty() || component == "." || component == "..")
    {
        bail!("Invalid map resource path {path:?}");
    }
    let parsed = Path::new(path);
    if parsed
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        bail!("Map resource path {path:?} must be a normalized relative path");
    }
    Ok(path.to_owned())
}

fn normalize_asset_path(path: &str) -> anyhow::Result<String> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains(':')
        || path.chars().any(char::is_control)
    {
        bail!("Invalid map asset path {path:?}");
    }
    let mut components = Vec::new();
    for component in path.split(['/', '\\']) {
        match component {
            "" | "." => {}
            ".." => {
                if components.pop().is_none() {
                    bail!("Map asset path {path:?} resolves outside the map root");
                }
            }
            name => components.push(name),
        }
    }
    if components.is_empty() {
        bail!("Invalid map asset path {path:?}");
    }
    Ok(components.join("/"))
}

fn validate_archive_entry(path: &str) -> anyhow::Result<String> {
    let path = path.strip_suffix('/').unwrap_or(path);
    if path.is_empty() {
        bail!("ZIP archive contains an empty entry path");
    }
    validate_resource_path(path).with_context(|| format!("Unsafe ZIP archive entry {path:?}"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Write,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    const MAP_JSON: &str = r#"{
        "metadata": {"name":"Test Chamber","author":"Antidino","version":"1.0.0","description":"Test"},
        "objects": [
            {"id":"floor","type":"model","model":"models/environment/floor.glb",
             "transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[10,1,10]}},
            {"id":"door","type":"prefab","prefab":"prefabs/door.rsprefab",
             "transform":{"position":[0,0,2],"rotation":[0,90,0],"scale":[1,1,1]}},
            {"id":"light_01","type":"light",
             "light":{"kind":"point","color":[1,1,1],"intensity":1000,"range":15},
             "transform":{"position":[0,4,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]
    }"#;

    fn archive_with(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut bytes);
            for (name, contents) in entries {
                writer
                    .start_file(*name, SimpleFileOptions::default())
                    .expect("test ZIP entry");
                writer.write_all(contents).expect("test ZIP data");
            }
            writer.finish().expect("finish test ZIP");
        }
        bytes.into_inner()
    }

    #[test]
    fn parses_map_json_and_degree_rotations() {
        let document = parse_document(MAP_JSON.as_bytes(), "test map").expect("valid map");
        assert_eq!(document.metadata.name, "Test Chamber");
        assert_eq!(document.objects.len(), 3);
        assert_eq!(document.objects[1].transform.rotation, [0.0, 90.0, 0.0]);
        assert_eq!(
            document.objects[2].light.as_ref().map(|light| light.range),
            Some(15.0)
        );
    }

    #[test]
    fn loads_rsmap_and_relative_resources_from_its_directory() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("rsource-map-test-{unique}"));
        fs::create_dir_all(root.join("models")).expect("create map fixture");
        fs::write(root.join("test.rsmap"), MAP_JSON).expect("write map fixture");
        let source = MapSource::open(root.join("test.rsmap")).expect("open rsmap");
        assert_eq!(
            source.load_map().expect("load rsmap").metadata.name,
            "Test Chamber"
        );
        assert!(source.ensure_resource("models/environment.glb").is_err());
        fs::create_dir_all(root.join("models").join("environment")).expect("create model folder");
        fs::write(
            root.join("models").join("environment").join("floor.glb"),
            b"model bytes",
        )
        .expect("write referenced model");
        assert!(
            source
                .ensure_resource("models/environment/floor.glb")
                .is_ok()
        );
        assert_eq!(
            source
                .read_resource("models/environment/floor.glb")
                .expect("read model"),
            b"model bytes"
        );
        assert!(source.read_resource("../outside").is_err());
        fs::remove_dir_all(root).expect("remove map fixture");
    }

    #[test]
    fn rejects_invalid_json_and_missing_resource_fields() {
        assert!(parse_document(b"{", "invalid.rsmap").is_err());
        let missing_model = br#"{"metadata":{"name":"x","version":"1"},"objects":[
          {"id":"x","type":"model","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        assert!(parse_document(missing_model, "missing-model.rsmap").is_err());
    }

    #[test]
    fn reads_map_and_assets_from_zip_without_extracting() {
        let bytes = archive_with(&[
            (MAP_DOCUMENT_PATH, MAP_JSON.as_bytes()),
            ("models/environment/floor.glb", b"glb bytes"),
            (
                "prefabs/door.rsprefab",
                b"{\"metadata\":{\"name\":\"door\",\"version\":\"1\"},\"objects\":[]}",
            ),
        ]);
        let archive =
            MapArchive::from_bytes(PathBuf::from("test.rscmap"), bytes).expect("valid archive");
        let source = MapSource::Archive(archive.clone());
        assert_eq!(source.load_map().expect("map").objects.len(), 3);
        assert_eq!(
            source
                .read_resource("models/environment/floor.glb")
                .expect("model bytes"),
            b"glb bytes"
        );
        assert!(source.load_prefab("prefabs/door.rsprefab").is_ok());
        assert!(archive.resource_paths().any(|path| path == "map.json"));
        assert_eq!(
            source
                .read_asset("models/environment/../../models/environment/floor.glb")
                .expect("normalized model URI"),
            b"glb bytes"
        );
        assert!(source.read_asset("../../outside.glb").is_err());
    }

    #[test]
    fn rejects_missing_map_and_unsafe_archive_paths() {
        let no_map = archive_with(&[("readme.txt", b"no map")]);
        assert!(MapArchive::from_bytes(PathBuf::from("missing.rscmap"), no_map).is_err());
        for unsafe_path in [
            "../outside",
            "folder/../../outside",
            "/absolute",
            "C:/drive",
            "folder\\asset",
        ] {
            let bytes = archive_with(&[
                (MAP_DOCUMENT_PATH, MAP_JSON.as_bytes()),
                (unsafe_path, b"unsafe"),
            ]);
            assert!(MapArchive::from_bytes(PathBuf::from("unsafe.rscmap"), bytes).is_err());
        }
        assert!(validate_resource_path("../outside").is_err());
        assert!(validate_resource_path("C:/outside").is_err());
    }

    #[test]
    fn rejects_corrupt_zip_data() {
        assert!(MapArchive::from_bytes(PathBuf::from("corrupt.rscmap"), vec![1, 2, 3]).is_err());
    }
}
