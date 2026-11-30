use std::sync::{Arc, Mutex};
use glam::Vec3;
use serde_json::{Map, Value};

pub enum GameCommand {
    SetPlayerSpeed(f32),
    SetPlayerPosition(Vec3),
    SpawnEntity(String),
    DestroyEntity(String),
    LoadHud { request_id: u32, hud_id: String },
    UpdateHud { request_id: u32, instance_id: u32, values: Map<String, Value> },
    SetHudVisibility { request_id: u32, instance_id: u32, visible: bool },
    UnloadHud { request_id: u32, instance_id: u32 },
}

#[derive(serde::Serialize)]
pub struct UiCommandResult {
    pub request_id: u32,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct GameCommandQueue {
    pub commands: Arc<Mutex<Vec<GameCommand>>>,
    ui_results: Arc<Mutex<Vec<UiCommandResult>>>,
}

impl GameCommandQueue {
    pub fn default() -> Self {
        Self {
            commands: Arc::new(Mutex::new(Vec::new())),
            ui_results: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn push(&self, command: GameCommand) {
        let mut commands = self.commands.lock().unwrap();
        commands.push(command);
    }

    pub fn push_ui_result(&self, result: UiCommandResult) {
        self.ui_results.lock().unwrap().push(result);
    }

    pub fn take_ui_results_json(&self) -> String {
        let results = std::mem::take(&mut *self.ui_results.lock().unwrap());
        serde_json::to_string(&results).unwrap_or_else(|_| "[]".to_owned())
    }

    /// Execute all pending commands using the provided handler.
    pub fn execute_pending<F>(&self, mut handler: F) -> usize
    where
        F: FnMut(GameCommand),
    {
        // Take all commands out of the queue.
        let pending = {
            let mut commands = self.commands.lock().unwrap();
            std::mem::take(&mut *commands)
        };

        let count = pending.len();

        // Execute commands without holding the mutex.
        for command in pending {
            handler(command);
        }

        count
    }

    pub fn is_empty(&self) -> bool {
        self.commands.lock().unwrap().is_empty()
    }

    pub fn len(&self) -> usize {
        self.commands.lock().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::{GameCommand, GameCommandQueue, UiCommandResult};

    #[test]
    fn ui_results_are_consumed_once_as_json() {
        let queue = GameCommandQueue::default();
        queue.push_ui_result(UiCommandResult {
            request_id: 7,
            ok: false,
            value: None,
            error: Some("unknown HUD".to_owned()),
        });

        let results: Value = serde_json::from_str(&queue.take_ui_results_json()).unwrap();
        assert_eq!(results, json!([{ "request_id": 7, "ok": false, "error": "unknown HUD" }]));
        assert_eq!(queue.take_ui_results_json(), "[]");
    }

    #[test]
    fn hud_commands_are_executed_in_queue_order() {
        let queue = GameCommandQueue::default();
        queue.push(GameCommand::LoadHud {
            request_id: 1,
            hud_id: "combat".to_owned(),
        });
        queue.push(GameCommand::UpdateHud {
            request_id: 2,
            instance_id: 7,
            values: Map::new(),
        });
        queue.push(GameCommand::SetHudVisibility {
            request_id: 3,
            instance_id: 7,
            visible: false,
        });
        queue.push(GameCommand::UnloadHud {
            request_id: 4,
            instance_id: 7,
        });

        let mut request_ids = Vec::new();
        let count = queue.execute_pending(|command| {
            let request_id = match command {
                GameCommand::LoadHud { request_id, .. }
                | GameCommand::UpdateHud { request_id, .. }
                | GameCommand::SetHudVisibility { request_id, .. }
                | GameCommand::UnloadHud { request_id, .. } => request_id,
                _ => panic!("unexpected non-HUD command"),
            };
            request_ids.push(request_id);
        });

        assert_eq!(count, 4);
        assert_eq!(request_ids, vec![1, 2, 3, 4]);
        assert!(queue.is_empty());
    }
}
