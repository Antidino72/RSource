use std::sync::{Arc, Mutex};
use glam::Vec3;

pub enum GameCommand {
    SetPlayerSpeed(f32),
    SetPlayerPosition(Vec3),
    SpawnEntity(String),
    DestroyEntity(String),
}

#[derive(Clone)]
pub struct GameCommandQueue {
    pub commands: Arc<Mutex<Vec<GameCommand>>>,
}

impl GameCommandQueue {
    pub fn default() -> Self {
        Self {
            commands: Arc::new(Mutex::new(Vec::new())),
        }
    }
        pub fn push(&self, command: GameCommand) {
        let mut commands = self.commands.lock().unwrap();
        commands.push(command);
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