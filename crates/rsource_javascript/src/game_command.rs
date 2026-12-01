use std::sync::{Arc, Mutex, MutexGuard};
use glam::Vec3;
use serde_json::{Map, Value};

fn lock_recover<'a, T>(mutex: &'a Mutex<T>, name: &str) -> MutexGuard<'a, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            eprintln!("[JavaScript command queue] Recovering poisoned {name} lock");
            poisoned.into_inner()
        }
    }
}

pub enum GameCommand {
    SetPlayerWalkSpeed { request_id: u32, speed: f32 },
    SetPlayerRunSpeed { request_id: u32, speed: f32 },
    SetPlayerPosition(Vec3),
    SpawnEntity(String),
    DestroyEntity(String),
    LoadMap { request_id: u32, path: String },
    UnloadMap { request_id: u32 },
    GetCurrentMap { request_id: u32 },
    LoadHud { request_id: u32, hud_id: String },
    UpdateHud { request_id: u32, instance_id: u32, values: Map<String, Value> },
    SetHudVisibility { request_id: u32, instance_id: u32, visible: bool },
    UnloadHud { request_id: u32, instance_id: u32 },
}

#[derive(serde::Serialize)]
pub struct GameCommandResult {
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
    results: Arc<Mutex<Vec<GameCommandResult>>>,
}

impl GameCommandQueue {
    pub fn default() -> Self {
        Self {
            commands: Arc::new(Mutex::new(Vec::new())),
            results: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn push(&self, command: GameCommand) {
        let mut commands = lock_recover(&self.commands, "commands");
        commands.push(command);
    }

    pub fn push_result(&self, result: GameCommandResult) {
        lock_recover(&self.results, "results").push(result);
    }

    pub fn take_results_json(&self) -> String {
        let results = std::mem::take(&mut *lock_recover(&self.results, "results"));
        let serialized = results
            .into_iter()
            .map(|result| match serde_json::to_string(&result) {
                Ok(result) => result,
                Err(error) => {
                    eprintln!(
                        "[JavaScript command queue] Unable to serialize response {}: {error}",
                        result.request_id
                    );
                    let message = format!("Unable to serialize command result: {error}");
                    let message = serde_json::to_string(&message)
                        .unwrap_or_else(|_| "\"Unable to serialize command result\"".to_owned());
                    format!(
                        "{{\"request_id\":{},\"ok\":false,\"error\":{message}}}",
                        result.request_id
                    )
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("[{serialized}]")
    }

    /// Execute all pending commands using the provided handler.
    pub fn execute_pending<F>(&self, mut handler: F) -> usize
    where
        F: FnMut(GameCommand),
    {
        // Take all commands out of the queue.
        let pending = {
            let mut commands = lock_recover(&self.commands, "commands");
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
        lock_recover(&self.commands, "commands").is_empty()
    }

    pub fn len(&self) -> usize {
        lock_recover(&self.commands, "commands").len()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::{GameCommand, GameCommandQueue, GameCommandResult};

    #[test]
    fn ui_results_are_consumed_once_as_json() {
        let queue = GameCommandQueue::default();
        queue.push_result(GameCommandResult {
            request_id: 7,
            ok: false,
            value: None,
            error: Some("unknown HUD".to_owned()),
        });

        let results: Value = serde_json::from_str(&queue.take_results_json()).unwrap();
        assert_eq!(results, json!([{ "request_id": 7, "ok": false, "error": "unknown HUD" }]));
        assert_eq!(queue.take_results_json(), "[]");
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
