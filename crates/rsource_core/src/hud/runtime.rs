use std::collections::HashMap;

use bevy::{
    asset::{AssetServer, LoadState, LoadedUntypedAsset},
    prelude::*,
};
use bevy_markup::{
    html::{HtmlUi, TemplateContext},
    style::{HtmlStylesheet, Stylesheet},
    template::HtmlTemplate,
};
use rsource_javascript::game_command::GameCommandResult;
use serde_json::{Map, Value};

use super::{HudBindingType, HudDefinition, HudRegistry};
use crate::{game_data::CommandQueue, game_data::GameData};

#[derive(Component)]
pub struct HudRoot(pub u32);

struct HudInstance {
    manifest_id: String,
    entity: Entity,
    template: Handle<HtmlTemplate>,
    stylesheet: Handle<Stylesheet>,
    dependencies: Vec<Handle<LoadedUntypedAsset>>,
    lifecycle: HudLifecycle,
    bindings: Map<String, Value>,
    applied_bindings: Map<String, Value>,
}

struct HudLifecycle {
    load_request_id: Option<u32>,
    visible: bool,
}

impl HudLifecycle {
    fn loading(request_id: u32) -> Self {
        Self {
            load_request_id: Some(request_id),
            visible: true,
        }
    }

    fn visibility(&self) -> Visibility {
        if self.load_request_id.is_some() {
            Visibility::Hidden
        } else if self.visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        }
    }

    fn complete_loading(&mut self) {
        self.take_pending_request();
    }

    fn take_pending_request(&mut self) -> Option<u32> {
        self.load_request_id.take()
    }
}

#[derive(Resource, Default)]
pub struct HudInstances {
    next_instance_id: u32,
    instances: HashMap<u32, HudInstance>,
}

impl HudInstances {
    fn allocate_id(&mut self) -> u32 {
        loop {
            self.next_instance_id = self.next_instance_id.wrapping_add(1).max(1);
            if !self.instances.contains_key(&self.next_instance_id) {
                return self.next_instance_id;
            }
        }
    }
}

pub fn start_hud(
    instance_store: &mut HudInstances,
    commands: &mut Commands,
    asset_server: &AssetServer,
    definition: &HudDefinition,
    request_id: u32,
) -> u32 {

    //debug
    eprintln!("Starting HUD: {}", definition.manifest.id);




    let instance_id = instance_store.allocate_id();
    let template: Handle<HtmlTemplate> =
        asset_server.load(format!("hud://{}", definition.template_asset));
    let stylesheet: Handle<Stylesheet> =
        asset_server.load(format!("hud://{}", definition.stylesheet_asset));
    let dependencies = definition
        .dependency_assets
        .iter()
        .map(|asset| {
            asset_server
                .load_builder()
                .load_untyped(format!("hud://{asset}"))
        })
        .collect();

    let mut bindings = Map::new();
    let mut template_context = TemplateContext::new();
    for (name, binding_type) in &definition.manifest.bindings {
        let value = match binding_type {
            HudBindingType::String => Value::String(String::new()),
            HudBindingType::Number => Value::from(0),
            HudBindingType::Boolean => Value::Bool(false),
            HudBindingType::Json => Value::Null,
        };
        template_context.insert(name.clone(), &value);
        bindings.insert(name.clone(), value);
    }

    // Apply bindings to template context on update
    let entity = commands
        .spawn((
            HudRoot(instance_id),
            HtmlUi::new(template.clone()),
            HtmlStylesheet(stylesheet.clone()),
            template_context,
            Node {
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Visibility::Hidden,
        ))
        .id();

    instance_store.instances.insert(
        instance_id,
        HudInstance {
            manifest_id: definition.manifest.id.clone(),
            entity,
            template,
            stylesheet,
            dependencies,
            lifecycle: HudLifecycle::loading(request_id),
            bindings: bindings.clone(),
            applied_bindings: bindings,
        },
    );
    instance_id
}

pub fn update_hud(
    instance_store: &mut HudInstances,
    registry: &HudRegistry,
    instance_id: u32,
    values: Map<String, Value>,
) -> Result<(), String> {
    let instance = instance_store
        .instances
        .get_mut(&instance_id)
        .ok_or_else(|| format!("Unknown HUD instance {instance_id}"))?;
    let definition = registry
        .get(&instance.manifest_id)
        .ok_or_else(|| format!("HUD manifest {:?} is no longer registered", instance.manifest_id))?;
    validate_bindings(definition, &values)?;
    instance.bindings.extend(values);
    Ok(())
}

pub fn set_hud_visibility(
    instance_store: &mut HudInstances,
    commands: &mut Commands,
    instance_id: u32,
    visible: bool,
) -> Result<(), String> {
    let instance = instance_store
        .instances
        .get_mut(&instance_id)
        .ok_or_else(|| format!("Unknown HUD instance {instance_id}"))?;
    instance.lifecycle.visible = visible;
    commands.entity(instance.entity).insert(instance.lifecycle.visibility());
    Ok(())
}

pub fn unload_hud(
    instance_store: &mut HudInstances,
    commands: &mut Commands,
    queue: &CommandQueue,
    instance_id: u32,
) -> Result<(), String> {
    let mut instance = instance_store
        .instances
        .remove(&instance_id)
        .ok_or_else(|| format!("Unknown HUD instance {instance_id}"))?;
    commands.entity(instance.entity).despawn();
    if let Some(request_id) = instance.lifecycle.take_pending_request() {
        queue.command_queue.push_result(GameCommandResult {
            request_id,
            ok: false,
            value: None,
            error: Some(format!("HUD instance {instance_id} was unloaded before loading completed")),
        });
    }
    Ok(())
}

pub fn apply_hud_bindings(
    mut instances: ResMut<HudInstances>,
    mut roots: Query<(&HudRoot, &mut TemplateContext)>,
) {
    for (root, mut context) in &mut roots {
        let Some(instance) = instances.instances.get_mut(&root.0) else {
            continue;
        };
        let changed = instance
            .bindings
            .iter()
            .filter(|(name, value)| instance.applied_bindings.get(*name) != Some(*value))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect::<Vec<_>>();
        for (name, value) in changed {
            context.insert(name.clone(), &value);
            instance.applied_bindings.insert(name, value);
        }
    }
}

pub fn complete_hud_loads(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut instances: ResMut<HudInstances>,
    queue: Res<CommandQueue>,
) {
    let pending = instances
        .instances
        .iter()
        .filter_map(|(id, instance)| {
            let request_id = instance.lifecycle.load_request_id?;
            let state = check_load_state(
                &asset_server,
                &instance.template,
                &instance.stylesheet,
                &instance.dependencies,
            );
            Some((*id, request_id, instance.entity, instance.lifecycle.visible, state))
        })
        .collect::<Vec<_>>();

    for (instance_id, request_id, entity, visible, state) in pending {
        match state {
            Ok(false) => {}
            Ok(true) => {
                if let Some(instance) = instances.instances.get_mut(&instance_id) {
                    instance.lifecycle.complete_loading();
                }
                commands.entity(entity).insert(if visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
                queue.command_queue.push_result(GameCommandResult {
                    request_id,
                    ok: true,
                    value: Some(Value::from(instance_id)),
                    error: None,
                });
            }
            Err(error) => {
                eprintln!("[HUD] {error}");
                instances.instances.remove(&instance_id);
                commands.entity(entity).despawn();
                queue.command_queue.push_result(GameCommandResult {
                    request_id,
                    ok: false,
                    value: None,
                    error: Some(error),
                });
            }
        }
    }
}

fn check_load_state(
    asset_server: &AssetServer,
    template: &Handle<HtmlTemplate>,
    stylesheet: &Handle<Stylesheet>,
    dependencies: &[Handle<LoadedUntypedAsset>],
) -> Result<bool, String> {
    let mut loaded = true;
    for (name, state) in [
        ("template", asset_server.load_state(template)),
        ("stylesheet", asset_server.load_state(stylesheet)),
    ] {
        match state {
            LoadState::Loaded => {}
            LoadState::Failed(error) => {
                return Err(format!("HUD {name} failed to load: {error}"));
            }
            LoadState::NotLoaded | LoadState::Loading => loaded = false,
        }
    }
    for (index, dependency) in dependencies.iter().enumerate() {
        match asset_server.load_state(dependency) {
            LoadState::Loaded => {}
            LoadState::Failed(error) => {
                return Err(format!("HUD dependency {index} failed to load: {error}"));
            }
            LoadState::NotLoaded | LoadState::Loading => loaded = false,
        }
    }
    if !loaded {
        return Ok(false);
    }

    let template_dependencies = asset_server.recursive_dependency_load_state(template.id());
    if template_dependencies.is_failed() {
        return Err(format!("HUD template dependencies failed to load: {template_dependencies:?}"));
    }
    let stylesheet_dependencies = asset_server.recursive_dependency_load_state(stylesheet.id());
    if stylesheet_dependencies.is_failed() {
        return Err(format!("HUD stylesheet dependencies failed to load: {stylesheet_dependencies:?}"));
    }
    if dependencies.iter().any(|dependency| {
        asset_server
            .recursive_dependency_load_state(dependency.id())
            .is_failed()
    }) {
        return Err("A HUD manifest dependency failed to load".to_owned());
    }
    Ok(loaded
        && template_dependencies.is_loaded()
        && stylesheet_dependencies.is_loaded()
        && dependencies.iter().all(|dependency| {
            asset_server
                .recursive_dependency_load_state(dependency.id())
                .is_loaded()
        }))
}

fn binding_matches(binding_type: &HudBindingType, value: &Value) -> bool {
    match binding_type {
        HudBindingType::String => value.is_string(),
        HudBindingType::Number => value.is_number(),
        HudBindingType::Boolean => value.is_boolean(),
        HudBindingType::Json => true,
    }
}

fn validate_bindings(definition: &HudDefinition, values: &Map<String, Value>) -> Result<(), String> {
    for (name, value) in values {
        let binding_type = definition
            .manifest
            .bindings
            .get(name)
            .ok_or_else(|| format!("Unknown binding {name:?} for HUD {:?}", definition.manifest.id))?;
        if !binding_matches(binding_type, value) {
            return Err(format!(
                "Binding {name:?} for HUD {:?} expects {binding_type:?}, got {}",
                definition.manifest.id,
                value_kind(value)
            ));
        }
    }
    Ok(())
}

fn value_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

pub fn create_ui_directory(game_data: &GameData) {
    if let Err(error) = std::fs::create_dir_all(game_data.paths.ui()) {
        eprintln!("[HUD] Cannot create Game/ui directory: {error}");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bevy::prelude::Visibility;
    use serde_json::{Map, Value, json};

    use super::{HudDefinition, HudInstances, validate_bindings};
    use crate::hud::{HudBindingType, HudManifest};

    fn definition() -> HudDefinition {
        HudDefinition {
            manifest: HudManifest {
                id: "combat".to_owned(),
                template: "combat.html".to_owned(),
                stylesheet: "combat.css".to_owned(),
                dependencies: Vec::new(),
                bindings: HashMap::from([
                    ("health".to_owned(), HudBindingType::Number),
                    ("name".to_owned(), HudBindingType::String),
                    ("active".to_owned(), HudBindingType::Boolean),
                    ("payload".to_owned(), HudBindingType::Json),
                ]),
            },
            template_asset: "combat/combat.html".to_owned(),
            stylesheet_asset: "combat/combat.css".to_owned(),
            dependency_assets: Vec::new(),
        }
    }

    #[test]
    fn allocates_distinct_instance_ids() {
        let mut instances = HudInstances::default();
        assert_ne!(instances.allocate_id(), instances.allocate_id());
    }

    #[test]
    fn visibility_is_deferred_until_loading_completes() {
        let mut lifecycle = super::HudLifecycle::loading(12);
        lifecycle.visible = false;
        assert!(matches!(lifecycle.visibility(), Visibility::Hidden));

        lifecycle.visible = true;
        assert!(matches!(lifecycle.visibility(), Visibility::Hidden));

        lifecycle.complete_loading();
        assert!(matches!(lifecycle.visibility(), Visibility::Visible));
    }

    #[test]
    fn pending_load_request_is_consumed_once() {
        let mut lifecycle = super::HudLifecycle::loading(12);

        assert_eq!(lifecycle.take_pending_request(), Some(12));
        assert_eq!(lifecycle.take_pending_request(), None);
    }

    #[test]
    fn accepts_declared_binding_types_and_json_values() {
        let values = json!({
            "health": 75,
            "name": "Ada",
            "active": true,
            "payload": { "level": 3 }
        })
        .as_object()
        .unwrap()
        .clone();

        assert!(validate_bindings(&definition(), &values).is_ok());
    }

    #[test]
    fn rejects_unknown_bindings_and_incompatible_types() {
        let definition = definition();
        let unknown = Map::from_iter([("unknown".to_owned(), Value::from(1))]);
        let incompatible = Map::from_iter([("health".to_owned(), Value::from("high"))]);

        assert!(validate_bindings(&definition, &unknown)
            .unwrap_err()
            .contains("Unknown binding"));
        assert!(validate_bindings(&definition, &incompatible)
            .unwrap_err()
            .contains("expects Number"));
    }
}