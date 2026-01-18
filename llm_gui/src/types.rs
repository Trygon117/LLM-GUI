use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tonic::transport::Channel;

// We define the bridge module here so everyone can access it via crate::types::bridge
pub mod bridge {
    tonic::include_proto!("llm_bridge");
}

pub type GrpcClient = Arc<Mutex<bridge::model_service_client::ModelServiceClient<Channel>>>;

#[derive(Debug, Clone)]
pub enum ParameterValue {
    Float(f64),
    Bool(bool),
    Text(String),
}

// Make fields 'pub' so view/update files can access them
pub struct LLMGui {
    pub input_value: String,
    pub chat_history: Vec<String>,
    pub status_message: String,
    pub client: Option<GrpcClient>,

    // Dynamic Config State
    pub param_defs: Vec<bridge::ParameterDefinition>,
    pub param_values: HashMap<String, ParameterValue>,
    
    // Metrics State
    pub metrics: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    // Chat
    InputChanged(String),
    SendPressed,
    
    // Network Lifecycle
    Connected(Result<bridge::model_service_client::ModelServiceClient<Channel>, String>),
    SchemaReceived(Result<bridge::SchemaResponse, String>),
    
    // Streaming
    TokenReceived(String),
    StreamFinished,
    ErrorOccurred(String),

    // Dynamic Controls
    FloatParamChanged(String, f64),
    BoolParamChanged(String, bool),
    TextParamChanged(String, String),
    UpdateConfigPressed,
    ConfigUpdated(Result<String, String>),
    
    // Metrics
    MetricsReceived(bridge::MetricPacket),
}