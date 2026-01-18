use iced::{Task, Theme};
use std::collections::HashMap;

mod types;
mod network;
mod view;
mod update;

use types::{LLMGui, Message};

fn main() -> iced::Result {
    tracing_subscriber::fmt::init();
    
    iced::application("LLM Research Interface", update::update, view::view)
        .theme(|_| Theme::Dark)
        .subscription(LLMGui::subscription)
        .run_with(LLMGui::new)
}

impl LLMGui {
    fn new() -> (Self, Task<Message>) {
        let connect_task = Task::perform(
            network::connect("http://127.0.0.1:50051".to_string()),
            Message::Connected,
        );

        (
            Self {
                input_value: String::new(),
                chat_history: Vec::new(),
                status_message: String::from("Connecting..."),
                client: None,
                param_defs: Vec::new(),
                param_values: HashMap::new(),
                metrics: HashMap::new(),
            },
            connect_task,
        )
    }
    
    fn subscription(&self) -> iced::Subscription<Message> {
        iced::Subscription::none()
    }
}