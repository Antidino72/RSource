use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
};

use bevy::prelude::Resource;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HudBindingType {
    String,
    Number,
    Boolean,
    Json,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudManifest {
    pub id: String,
    pub template: String,
    pub stylesheet: String,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub bindings: HashMap<String, HudBindingType>,
}

#[derive(Clone, Debug)]
pub struct HudDefinition {
    pub manifest: HudManifest,
    pub template_asset: String,
    pub stylesheet_asset: String,
    pub dependency_assets: Vec<String>,
}

#[derive(Resource, Default)]
pub struct HudRegistry {
    definitions: HashMap<String, HudDefinition>,
}

impl HudRegistry {
    pub fn discover(root: &Path) -> (Self, Vec<String>) {
        let canonical_root = match root.canonicalize() {
            Ok(path) => {
                path
            },
            Err(error) => {
                return (
                    Self::default(),
                    vec![format!("Cannot open HUD directory {}: {error}", root.display())],
                );
            }
        };

        let mut manifests = Vec::new();
        let mut diagnostics = Vec::new();
        if let Err(error) = collect_manifests(&canonical_root, &canonical_root, &mut manifests) {
            diagnostics.push(format!(
                "Cannot scan HUD directory {}: {error}",
                canonical_root.display()
            ));
        }
        manifests.sort();

        let mut definitions = HashMap::new();
        let mut duplicate_ids = HashSet::new();
        for manifest_path in manifests {
            let result = read_definition(&canonical_root, &manifest_path);
            let definition = match result {
                Ok(definition) => definition,
                Err(error) => {
                    diagnostics.push(format!("{}: {error:#}", manifest_path.display()));
                    continue;
                }
            };
            let id = definition.manifest.id.clone();
            if duplicate_ids.contains(&id) {
                continue;
            }
            if definitions.remove(&id).is_some() {
                duplicate_ids.insert(id.clone());
                diagnostics.push(format!("HUD ID {id:?} is declared more than once"));
                continue;
            }
            definitions.insert(id, definition);
        }

        (Self { definitions }, diagnostics)
    }

    pub fn get(&self, id: &str) -> Option<&HudDefinition> {
        self.definitions.get(id)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.definitions.len()
    }
}

fn collect_manifests(root: &Path, directory: &Path, paths: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_manifests(root, &entry.path(), paths)?;
        } else if file_type.is_file() && entry.file_name() == "registry.json" {
            let path = entry.path().canonicalize()?;
            if path.starts_with(root) {
                paths.push(path);
            }
        }
    }
    Ok(())
}

fn read_definition(root: &Path, manifest_path: &Path) -> anyhow::Result<HudDefinition> {
    let bytes = fs::read(manifest_path)?;
    let manifest: HudManifest = serde_json::from_slice(&bytes)?;
    validate_id(&manifest.id)?;
    let manifest_directory = manifest_path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Manifest has no parent directory"))?;

    let template_asset = resolve_asset(root, manifest_directory, &manifest.template)?;
    let stylesheet_asset = resolve_asset(root, manifest_directory, &manifest.stylesheet)?;
    if !Path::new(&manifest.template)
        .extension()
        .is_some_and(|extension| extension == "html" || extension == "md" || extension == "markdown")
    {
        anyhow::bail!("template must use .html, .md, or .markdown extension");
    }
    if Path::new(&manifest.stylesheet).extension().is_none_or(|extension| extension != "css") {
        anyhow::bail!("stylesheet must use the .css extension");
    }

    let dependency_assets = manifest
        .dependencies
        .iter()
        .map(|dependency| resolve_asset(root, manifest_directory, dependency))
        .collect::<anyhow::Result<Vec<_>>>()?;

    Ok(HudDefinition {
        manifest,
        template_asset,
        stylesheet_asset,
        dependency_assets,
    })
}

fn validate_id(id: &str) -> anyhow::Result<()> {
    if id.is_empty()
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
    {
        anyhow::bail!("HUD ID must contain only ASCII letters, digits, '_' or '-'");
    }
    Ok(())
}

fn resolve_asset(root: &Path, manifest_directory: &Path, relative: &str) -> anyhow::Result<String> {
    let path = Path::new(relative);
    if relative.is_empty()
        || relative.contains('\\')
        || relative.contains('#')
        || relative.contains(':')
        || path.is_absolute()
        || path.components().any(|component| !matches!(component, Component::Normal(_)))
    {
        anyhow::bail!("asset path {relative:?} must be a relative path without traversal");
    }

    let canonical = manifest_directory.join(path).canonicalize().map_err(|error| {
        anyhow::anyhow!("asset {relative:?} is missing or unreadable: {error}")
    })?;
    if !canonical.starts_with(root) || !canonical.is_file() {
        anyhow::bail!("asset {relative:?} must resolve to a file inside Game/ui");
    }
    let relative_path = canonical.strip_prefix(root)?;
    Ok(relative_path.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicUsize, Ordering},
    };

    use super::HudRegistry;

    static NEXT_TEMP_DIR: AtomicUsize = AtomicUsize::new(0);

    struct TempDirectory(PathBuf);

    impl TempDirectory {
        fn new() -> Self {
            let suffix = NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rsource-hud-registry-{}-{suffix}",
                std::process::id()
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn add_hud(&self, folder: &str, manifest: &str) {
            let directory = self.0.join(folder);
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join("hud.html"), "<div>{{ value }}</div>").unwrap();
            fs::write(directory.join("hud.css"), "div { color: red; }").unwrap();
            fs::write(directory.join("manifest.json"), manifest).unwrap();
        }
    }

    impl Drop for TempDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn discovers_manifest_and_rejects_missing_dependencies() {
        let directory = TempDirectory::new();
        directory.add_hud(
            "valid",
            r#"{"id":"overlay","template":"hud.html","stylesheet":"hud.css","dependencies":["hud.css"],"bindings":{"value":"string"}}"#,
        );
        directory.add_hud(
            "missing",
            r#"{"id":"broken","template":"hud.html","stylesheet":"hud.css","dependencies":["absent.png"]}"#,
        );

        let (registry, diagnostics) = HudRegistry::discover(&directory.0);

        assert_eq!(registry.len(), 1);
        assert!(registry.get("overlay").is_some());
        assert_eq!(
            registry.get("overlay").unwrap().dependency_assets,
            vec!["valid/hud.css"]
        );
        assert!(diagnostics.iter().any(|message| message.contains("absent.png")));
    }

    #[test]
    fn rejects_traversal_and_duplicate_ids() {
        let directory = TempDirectory::new();
        directory.add_hud(
            "outside",
            r#"{"id":"outside","template":"../secret.html","stylesheet":"hud.css"}"#,
        );
        directory.add_hud(
            "absolute",
            r#"{"id":"absolute","template":"/tmp/secret.html","stylesheet":"hud.css"}"#,
        );
        directory.add_hud(
            "first",
            r#"{"id":"duplicate","template":"hud.html","stylesheet":"hud.css"}"#,
        );
        directory.add_hud(
            "second",
            r#"{"id":"duplicate","template":"hud.html","stylesheet":"hud.css"}"#,
        );

        let (registry, diagnostics) = HudRegistry::discover(&directory.0);

        assert_eq!(registry.len(), 0);
        assert!(diagnostics.iter().any(|message| message.contains("traversal")));
        assert!(diagnostics.iter().any(|message| message.contains("relative path")));
        assert!(diagnostics.iter().any(|message| message.contains("more than once")));
    }

    #[test]
    fn rejects_invalid_binding_types() {
        let directory = TempDirectory::new();
        directory.add_hud(
            "invalid",
            r#"{"id":"invalid","template":"hud.html","stylesheet":"hud.css","bindings":{"value":"integer"}}"#,
        );

        let (registry, diagnostics) = HudRegistry::discover(&directory.0);

        assert_eq!(registry.len(), 0);
        assert_eq!(diagnostics.len(), 1);
    }
}