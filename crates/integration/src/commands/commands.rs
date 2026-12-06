
use std::{
    sync::mpsc::{self, Sender},
    thread::{self, JoinHandle},
};

use discord_presence::{Client, Event};

enum DiscordCommand {
    UpdateActivity(String),
    Shutdown,
}

pub struct ClientDiscord {
    sender: Sender<DiscordCommand>,
    thread: Option<JoinHandle<()>>,
}

impl ClientDiscord {
    pub fn new(client_id: u64) -> Self {
        let (sender, receiver) = mpsc::channel::<DiscordCommand>();

        let thread = thread::spawn(move || {
            let mut client = Client::new(client_id);

            println!("Starting Discord...");
            client.start();

            println!("Waiting for Discord connection...");

            match client.block_until_event(Event::Ready) {
                Ok(_) => println!("Discord is ready!"),
                Err(error) => {
                    eprintln!("Failed to connect to Discord: {error}");
                    return;
                }
            }

            println!("Discord is connected.");
            while let Ok(command) = receiver.recv() {
                match command {
                    DiscordCommand::UpdateActivity(activity) => {
                        match client.set_activity(|act| act.state(&activity)) {
                            Ok(_) => println!(
                                "Discord activity set to: {activity}"
                            ),
                            Err(error) => eprintln!(
                                "Failed to update Discord activity: {error}"
                            ),
                        }
                    }

                    DiscordCommand::Shutdown => {
                        println!("Stopping Discord thread...");
                        break;
                    }
                }
            }

            println!("Discord thread stopped.");
        });

        Self {
            sender,
            thread: Some(thread),
        }
    }

    pub fn update_activity(&self, activity: &str) ->Result<(), String> {
        if let Err(error) = self.sender.send(
            DiscordCommand::UpdateActivity(activity.to_string())
        ) {
            return Err("Failed to send Discord command: {error}".parse().unwrap());
        }
        Ok(())
    }

    pub fn shutdown(&mut self) {
        let _ = self.sender.send(DiscordCommand::Shutdown);

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ClientDiscord {
    fn drop(&mut self) {
        self.shutdown();
    }
}
