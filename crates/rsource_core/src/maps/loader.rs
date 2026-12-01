use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use anyhow::bail;
use avian3d::prelude::{Collider, RigidBody, TrimeshFlags};
use bevy::asset::{AssetPath, LoadState};
use bevy::gltf::{Gltf, GltfMesh, GltfNode};
use bevy::prelude::*;
use rsource_ressources::maps::{
    LightData, MapDocument, MapObject, MapSource, MapTransform, ObjectKind, validate_resource_path,
};

// Caps total expansion work to bound memory without constraining prefab nesting depth.
const MAX_RESOLVED_OBJECTS: usize = 1_000_000;

#[derive(Clone, Resource)]
pub struct PreparedMap {
    pub metadata: rsource_ressources::maps::MapMetadata,
    pub objects: Vec<PreparedObject>,
    source: MapSource,
    is_instantiated: bool,
}

#[derive(Resource, Default)]
pub struct MapRuntimeState {
    active: Option<PreparedMap>,
    roots: Vec<Entity>,
}

impl MapRuntimeState {
    pub fn current_metadata(&self) -> Option<&rsource_ressources::maps::MapMetadata> {
        self.active.as_ref().map(|map| &map.metadata)
    }

    pub fn load(
        &mut self,
        map: PreparedMap,
        map_assets: &super::asset_source::MapAssetSource,
        commands: &mut Commands,
    ) -> anyhow::Result<rsource_ressources::maps::MapMetadata> {
        map_assets.mount(map.source.clone())?;
        for entity in self.roots.drain(..) {
            commands.entity(entity).despawn();
        }
        let metadata = map.metadata.clone();
        self.active = Some(map);
        Ok(metadata)
    }

    pub fn unload(
        &mut self,
        map_assets: &super::asset_source::MapAssetSource,
        commands: &mut Commands,
    ) -> anyhow::Result<()> {
        map_assets.clear()?;
        for entity in self.roots.drain(..) {
            commands.entity(entity).despawn();
        }
        self.active = None;
        Ok(())
    }
}

#[derive(Clone)]
pub struct PreparedObject {
    pub id: String,
    pub transform: Transform,
    pub parent: Option<usize>,
    pub content: PreparedObjectContent,
}

#[derive(Clone)]
pub enum PreparedObjectContent {
    Empty,
    Model { path: String },
    Light(LightData),
}

impl PreparedMap {
    pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let source = MapSource::open(path)?;
        Self::from_source(source)
    }

    pub fn from_source(source: MapSource) -> anyhow::Result<Self> {
        let document = source.load_map()?;
        let objects = resolve_objects(&source, &document)?;
        Ok(Self {
            metadata: document.metadata,
            objects,
            source,
            is_instantiated: false,
        })
    }
}

enum ResolveWork {
    Object {
        object: MapObject,
        parent: Option<usize>,
    },
    ExitPrefab(String),
}

fn resolve_objects(
    source: &MapSource,
    document: &MapDocument,
) -> anyhow::Result<Vec<PreparedObject>> {
    let mut resolved = Vec::new();
    let mut prefabs = HashMap::<String, MapDocument>::new();
    let mut active_prefabs = HashSet::<String>::new();
    let mut prefab_stack = Vec::<String>::new();
    let mut pending = document
        .objects
        .iter()
        .rev()
        .cloned()
        .map(|object| ResolveWork::Object {
            object,
            parent: None,
        })
        .collect::<Vec<_>>();

    while let Some(work) = pending.pop() {
        let (object, parent) = match work {
            ResolveWork::Object { object, parent } => (object, parent),
            ResolveWork::ExitPrefab(path) => {
                active_prefabs.remove(&path);
                prefab_stack.pop();
                continue;
            }
        };
        if resolved.len() >= MAX_RESOLVED_OBJECTS {
            bail!(
                "Map {} expands beyond the {MAX_RESOLVED_OBJECTS} object safety limit",
                source.description()
            );
        }
        let transform = make_transform(&object.transform);
        let index = resolved.len();
        let content = match object.kind {
            ObjectKind::Model => {
                let path = required_reference(object.model.as_deref(), "model", &object.id)?;
                anyhow::Context::with_context(source.ensure_resource(path), || {
                    format!(
                        "Model {path:?} referenced by object {:?} is missing",
                        object.id
                    )
                })?;
                PreparedObjectContent::Model {
                    path: path.to_owned(),
                }
            }
            ObjectKind::Light => {
                let light = anyhow::Context::context(
                    object.light,
                    "Light object data disappeared during map resolution",
                )?;
                if light.kind != "point" {
                    bail!(
                        "Unsupported light kind {:?} on object {:?}; only point lights are currently supported",
                        light.kind,
                        object.id
                    );
                }
                PreparedObjectContent::Light(light)
            }
            ObjectKind::Prefab => {
                let path = required_reference(object.prefab.as_deref(), "prefab", &object.id)?;
                let path = validate_resource_path(path)?;
                if active_prefabs.contains(&path) {
                    let cycle_start = prefab_stack
                        .iter()
                        .position(|ancestor| ancestor == &path)
                        .unwrap_or(0);
                    let mut cycle = prefab_stack[cycle_start..].to_vec();
                    cycle.push(path.clone());
                    bail!(
                        "Circular prefab reference in {}: {}",
                        source.description(),
                        cycle.join(" -> ")
                    );
                }
                let prefab = if let Some(prefab) = prefabs.get(&path) {
                    prefab.clone()
                } else {
                    let prefab = anyhow::Context::with_context(source.load_prefab(&path), || {
                        format!("Cannot resolve prefab {path:?}")
                    })?;
                    prefabs.insert(path.clone(), prefab.clone());
                    prefab
                };
                active_prefabs.insert(path.clone());
                prefab_stack.push(path.clone());
                pending.push(ResolveWork::ExitPrefab(path));
                for child in prefab.objects.into_iter().rev() {
                    pending.push(ResolveWork::Object {
                        object: child,
                        parent: Some(index),
                    });
                }
                PreparedObjectContent::Empty
            }
        };
        resolved.push(PreparedObject {
            id: object.id,
            transform,
            parent,
            content,
        });
    }
    Ok(resolved)
}

fn required_reference<'a>(
    value: Option<&'a str>,
    name: &str,
    object_id: &str,
) -> anyhow::Result<&'a str> {
    anyhow::Context::with_context(value, || {
        format!("Object {object_id:?} is missing its {name} reference")
    })
}

fn make_transform(transform: &MapTransform) -> Transform {
    Transform {
        translation: Vec3::from_array(transform.position),
        rotation: Quat::from_euler(
            EulerRot::XYZ,
            transform.rotation[0].to_radians(),
            transform.rotation[1].to_radians(),
            transform.rotation[2].to_radians(),
        ),
        scale: Vec3::from_array(transform.scale),
    }
}

pub struct MapRuntimePlugin;

impl Plugin for MapRuntimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapRuntimeState>()
            .add_systems(Startup, mount_prepared_map_assets)
            .add_systems(Update, (instantiate_prepared_map, finish_model_loading));
    }
}

fn mount_prepared_map_assets(
    map: Option<Res<PreparedMap>>,
    map_assets: Res<super::asset_source::MapAssetSource>,
    mut state: ResMut<MapRuntimeState>,
) {
    let Some(map) = map else {
        return;
    };
    if let Err(error) = map_assets.mount(map.source.clone()) {
        eprintln!("Unable to mount map resources: {error:#}");
        return;
    }
    state.active = Some(map.clone());
}

#[derive(Component)]
struct PendingMapModel {
    handle: Handle<Gltf>,
    path: String,
}

fn instantiate_prepared_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut state: ResMut<MapRuntimeState>,
) {
    let Some(map) = state.active.as_mut() else {
        return;
    };
    if map.is_instantiated {
        return;
    }

    let mut entities = Vec::with_capacity(map.objects.len());
    let mut roots = Vec::new();
    for object in &map.objects {
        let mut entity = commands.spawn((Name::new(object.id.clone()), object.transform));
        match &object.content {
            PreparedObjectContent::Empty => {}
            PreparedObjectContent::Model { path } => {
                let asset_path =
                    AssetPath::from_path_buf(PathBuf::from(path.as_str())).with_source("map");
                let handle = asset_server.load(asset_path);
                entity.insert(PendingMapModel {
                    handle,
                    path: path.clone(),
                });
            }
            PreparedObjectContent::Light(light) => {
                entity.insert(PointLight {
                    color: Color::srgb(light.color[0], light.color[1], light.color[2]),
                    intensity: light.intensity,
                    range: light.range,
                    ..default()
                });
            }
        }
        let entity_id = entity.id();
        if object.parent.is_none() {
            roots.push(entity_id);
        }
        if let Some(parent) = object
            .parent
            .and_then(|parent| entities.get(parent))
            .copied()
        {
            commands.entity(parent).add_child(entity_id);
        }
        entities.push(entity_id);
    }
    map.is_instantiated = true;
    state.roots = roots;
}

fn finish_model_loading(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pending_models: Query<(Entity, &PendingMapModel)>,
    gltfs: Res<Assets<Gltf>>,
    gltf_meshes: Res<Assets<GltfMesh>>,
    gltf_nodes: Res<Assets<GltfNode>>,
    meshes: Res<Assets<Mesh>>,
) {
    for (entity, pending) in &pending_models {
        let Some(gltf) = gltfs.get(&pending.handle) else {
            if let Some(LoadState::Failed(error)) = asset_server.get_load_state(pending.handle.id())
            {
                eprintln!("Unable to load map model {:?}: {error}", pending.path);
                commands.entity(entity).remove::<PendingMapModel>();
            }
            continue;
        };
        let Some(scene) = gltf.scenes.first() else {
            eprintln!("Loaded map model {:?} contains no scene", pending.path);
            commands.entity(entity).remove::<PendingMapModel>();
            continue;
        };

        let mut collider_parts = Vec::new();
        let mut dependencies_ready = true;
        for node_handle in &gltf.nodes {
            let Some(node) = gltf_nodes.get(node_handle) else {
                dependencies_ready = false;
                break;
            };
            let Some(mesh_handle) = &node.mesh else {
                continue;
            };
            let Some(gltf_mesh) = gltf_meshes.get(mesh_handle) else {
                dependencies_ready = false;
                break;
            };
            for primitive in &gltf_mesh.primitives {
                let Some(mesh) = meshes.get(&primitive.mesh) else {
                    dependencies_ready = false;
                    break;
                };
                collider_parts.push((mesh.clone(), node.transform));
            }
            if !dependencies_ready {
                break;
            }
        }
        if !dependencies_ready {
            continue;
        }

        let scene_entity = commands.spawn(WorldAssetRoot(scene.clone())).id();
        commands.entity(entity).add_child(scene_entity);
        for (mesh, transform) in collider_parts {
            match Collider::trimesh_from_mesh_with_config(&mesh, TrimeshFlags::all()) {
                Some(collider) => {
                    let collider_entity = commands
                        .spawn((collider, RigidBody::Static, transform))
                        .id();
                    commands.entity(entity).add_child(collider_entity);
                }
                None => eprintln!("Unable to create map model collider for {:?}", pending.path),
            }
        }
        commands.entity(entity).remove::<PendingMapModel>();
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Write, path::PathBuf};

    use rsource_ressources::maps::MapArchive;
    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    fn zip(entries: &[(&str, &[u8])]) -> MapSource {
        let mut bytes = std::io::Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut bytes);
            for (name, value) in entries {
                writer
                    .start_file(*name, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(value).unwrap();
            }
            writer.finish().unwrap();
        }
        MapSource::Archive(
            MapArchive::from_bytes(PathBuf::from("test.rscmap"), bytes.into_inner()).unwrap(),
        )
    }

    #[test]
    fn resolves_nested_prefabs_and_composes_hierarchical_transforms() {
        let map_json = br#"{"metadata":{"name":"map","version":"1"},"objects":[
          {"id":"root","type":"prefab","prefab":"prefabs/a.rsprefab","transform":{"position":[2,0,0],"rotation":[0,90,0],"scale":[1,1,1]}}
        ]}"#;
        let prefab_a = br#"{"metadata":{"name":"a","version":"1"},"objects":[
          {"id":"nested","type":"prefab","prefab":"prefabs/b.rsprefab","transform":{"position":[1,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        let prefab_b = br#"{"metadata":{"name":"b","version":"1"},"objects":[
          {"id":"wall","type":"model","model":"models/wall.glb","transform":{"position":[0,0,1],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        let source = zip(&[
            ("map.json", map_json),
            ("prefabs/a.rsprefab", prefab_a),
            ("prefabs/b.rsprefab", prefab_b),
            ("models/wall.glb", b"model"),
        ]);
        let map = PreparedMap::from_source(source).expect("nested map resolves");
        assert_eq!(map.objects.len(), 3);
        assert!(matches!(
            map.objects[0].content,
            PreparedObjectContent::Empty
        ));
        assert_eq!(map.objects[1].parent, Some(0));
        assert_eq!(map.objects[2].parent, Some(1));
        assert_eq!(
            map.objects[2].transform.translation,
            Vec3::new(0.0, 0.0, 1.0)
        );
    }

    #[test]
    fn reports_missing_model_prefab_and_cycles() {
        let map_json = br#"{"metadata":{"name":"map","version":"1"},"objects":[
          {"id":"missing","type":"model","model":"models/missing.glb","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        assert!(PreparedMap::from_source(zip(&[("map.json", map_json)])).is_err());

        let map_json = br#"{"metadata":{"name":"map","version":"1"},"objects":[
          {"id":"missing","type":"prefab","prefab":"prefabs/missing.rsprefab","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        assert!(PreparedMap::from_source(zip(&[("map.json", map_json)])).is_err());

        let map_json = br#"{"metadata":{"name":"map","version":"1"},"objects":[
          {"id":"a","type":"prefab","prefab":"prefabs/a.rsprefab","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        let prefab = br#"{"metadata":{"name":"a","version":"1"},"objects":[
          {"id":"again","type":"prefab","prefab":"prefabs/a.rsprefab","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}
        ]}"#;
        let source = zip(&[("map.json", map_json), ("prefabs/a.rsprefab", prefab)]);
        let error = match PreparedMap::from_source(source) {
            Ok(_) => panic!("circular prefab should fail"),
            Err(error) => error,
        };
        assert!(error.to_string().contains("Circular prefab"));
    }

    #[test]
    fn resolves_deep_prefab_nesting_without_recursive_calls() {
        const DEPTH: usize = 1_200;
        let mut entries = vec![
            (
                "map.json".to_owned(),
                br#"{"metadata":{"name":"deep","version":"1"},"objects":[{"id":"root","type":"prefab","prefab":"prefabs/0.rsprefab","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}]}"#.to_vec(),
            ),
        ];
        for index in 0..DEPTH {
            let object = if index + 1 == DEPTH {
                r#"{"id":"leaf","type":"model","model":"models/leaf.glb","transform":{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}"#.to_owned()
            } else {
                format!(
                    r#"{{"id":"next","type":"prefab","prefab":"prefabs/{}.rsprefab","transform":{{"position":[0,0,0],"rotation":[0,0,0],"scale":[1,1,1]}}}}"#,
                    index + 1
                )
            };
            let document =
                format!(r#"{{"metadata":{{"name":"prefab","version":"1"}},"objects":[{object}]}}"#);
            entries.push((format!("prefabs/{index}.rsprefab"), document.into_bytes()));
        }
        entries.push(("models/leaf.glb".to_owned(), b"model".to_vec()));
        let entries = entries
            .iter()
            .map(|(path, value)| (path.as_str(), value.as_slice()))
            .collect::<Vec<_>>();
        let map = PreparedMap::from_source(zip(&entries)).expect("deep prefab tree resolves");
        assert_eq!(map.objects.len(), DEPTH + 1);
    }
}
