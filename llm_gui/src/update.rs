use iced::Task;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, error};
use crate::types::{LLMGui, Message, ParameterValue, bridge};
use crate::network;

pub fn update(state: &mut LLMGui, message: Message) -> Task<Message> {
    match message {
        Message::Connected(result) => {
            match result {
                Ok(client) => {
                    info!("NETWORK: Connected! Starting Schema and Metrics streams.");
                    state.status_message = String::from("Connected.");
                    state.client = Some(Arc::new(Mutex::new(client)));
                    
                    let client_1 = state.client.as_ref().unwrap().clone();
                    let client_2 = state.client.as_ref().unwrap().clone();

                    // Start both background tasks at once
                    Task::batch(vec![
                        Task::perform(network::get_schema(client_1), Message::SchemaReceived),
                        Task::run(network::stream_metrics(client_2), |msg| msg)
                    ])
                }
                Err(e) => {
                    error!("NETWORK ERROR: {}", e);
                    state.status_message = format!("Connection failed: {}", e);
                    Task::none()
                }
            }
        }
        Message::SchemaReceived(result) => {
            match result {
                Ok(response) => {
                    info!("SCHEMA: Received {} params.", response.parameters.len());
                    state.param_defs = response.parameters;
                    // Initialize values map
                    for param in &state.param_defs {
                        let val = match param.widget_type.as_str() {
                            "toggle" => ParameterValue::Bool(param.bool_value),
                            "text" => ParameterValue::Text(param.string_value.clone()),
                            _ => ParameterValue::Float(param.float_value),
                        };
                        state.param_values.insert(param.name.clone(), val);
                    }
                }
                Err(e) => state.status_message = format!("Schema Error: {}", e),
            }
            Task::none()
        }
        Message::MetricsReceived(packet) => {
            for metric in packet.metrics {
                let val_str = match metric.value {
                    Some(bridge::metric_value::Value::FloatVal(v)) => format!("{:.1}", v),
                    Some(bridge::metric_value::Value::StringVal(s)) => s,
                    None => "N/A".to_string(),
                };
                state.metrics.insert(metric.name, val_str);
            }
            Task::none()
        }
        Message::InputChanged(val) => {
            state.input_value = val;
            Task::none()
        }
        Message::SendPressed => {
            if state.client.is_none() || state.input_value.is_empty() { return Task::none(); }
            
            let prompt = state.input_value.clone();
            state.chat_history.push(format!("You: {}\nAI: ", prompt));
            state.input_value.clear();
            state.status_message = String::from("Generating...");

            let client = state.client.as_ref().unwrap().clone();
            Task::run(network::generate_response(client, prompt), |msg| msg)
        }
        Message::TokenReceived(token) => {
            if let Some(last) = state.chat_history.last_mut() {
                last.push_str(&token);
            }
            Task::none()
        }
        Message::StreamFinished => {
            state.status_message = String::from("Ready");
            Task::none()
        }
        Message::ErrorOccurred(e) => {
            state.status_message = format!("Error: {}", e);
            if let Some(last) = state.chat_history.last_mut() {
                last.push_str(&format!("\n[ERR: {}]", e));
            }
            Task::none()
        }
        // Dynamic Controls
        Message::FloatParamChanged(name, val) => {
            state.param_values.insert(name, ParameterValue::Float(val));
            Task::none()
        }
        Message::BoolParamChanged(name, val) => {
            state.param_values.insert(name, ParameterValue::Bool(val));
            Task::none()
        }
        Message::TextParamChanged(name, val) => {
            state.param_values.insert(name, ParameterValue::Text(val));
            Task::none()
        }
        Message::UpdateConfigPressed => {
            if let Some(client) = &state.client {
                let mut json_parts = Vec::new();
                for (key, val) in &state.param_values {
                    match val {
                        ParameterValue::Float(v) => json_parts.push(format!("\"{}\": {:.4}", key, v)),
                        ParameterValue::Bool(v) => json_parts.push(format!("\"{}\": {}", key, v)),
                        ParameterValue::Text(v) => json_parts.push(format!("\"{}\": \"{}\"", key, v)),
                    }
                }
                let json_payload = format!("{{ {} }}", json_parts.join(", "));
                let client_clone = client.clone();
                Task::perform(network::update_config(client_clone, json_payload), Message::ConfigUpdated)
            } else {
                Task::none()
            }
        }
        Message::ConfigUpdated(result) => {
            match result {
                Ok(msg) => state.status_message = format!("Server: {}", msg),
                Err(e) => state.status_message = format!("Update Failed: {}", e),
            }
            Task::none()
        }
    }
}