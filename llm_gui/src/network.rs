use crate::types::{Message};
use crate::types::bridge::{model_service_client::ModelServiceClient, ChatRequest, ConfigPayload, SchemaResponse, Empty, MetricPacket};
use iced::futures::{stream, Stream, StreamExt};
use std::sync::Arc;
use tokio::sync::Mutex;
use tonic::transport::{Channel, Endpoint};
use std::time::Duration;

pub type GrpcClient = Arc<Mutex<ModelServiceClient<Channel>>>;

pub async fn connect(url: String) -> Result<ModelServiceClient<Channel>, String> {
    println!("DEBUG: [1/4] connect() called with URL: {}", url);
    
    // 1. Build Endpoint
    let endpoint = match Endpoint::from_shared(url.clone()) {
        Ok(e) => {
            println!("DEBUG: [2/4] Endpoint created successfully.");
            e.connect_timeout(Duration::from_secs(2)) // 2 Second Timeout
        },
        Err(e) => {
            println!("DEBUG: [ERROR] Invalid URL: {}", e);
            return Err(format!("Invalid URL: {}", e));
        }
    };

    // 2. Attempt Connection
    println!("DEBUG: [3/4] Attempting TCP handshake (Timeout: 2s)...");
    match endpoint.connect().await {
        Ok(channel) => {
            println!("DEBUG: [4/4] Connection SUCCESS!");
            Ok(ModelServiceClient::new(channel))
        },
        Err(e) => {
            println!("DEBUG: [ERROR] Handshake failed: {:?}", e);
            Err(format!("Connect Failed: {}", e))
        }
    }
}

pub async fn get_schema(client: GrpcClient) -> Result<SchemaResponse, String> {
    println!("DEBUG: Requesting Schema from Python...");
    let mut locked_client = client.lock().await;
    
    match locked_client.get_config_schema(Empty {}).await {
        Ok(response) => {
             println!("DEBUG: Schema received! Param count: {}", response.get_ref().parameters.len());
             Ok(response.into_inner())
        }
        Err(e) => {
            println!("DEBUG: [ERROR] Schema fetch failed: {:?}", e);
            Err(e.to_string())
        }
    }
}

pub async fn update_config(client: GrpcClient, json_config: String) -> Result<String, String> {
    let mut locked_client = client.lock().await;
    let request = tonic::Request::new(ConfigPayload { json_config });

    match locked_client.update_config(request).await {
        Ok(response) => {
            let resp = response.into_inner();
            if resp.success { Ok(resp.message) } else { Err(resp.message) }
        }
        Err(e) => Err(e.to_string()),
    }
}

pub fn generate_response(client: GrpcClient, prompt: String) -> impl Stream<Item = Message> {
    stream::once(async move {
        let mut locked_client = client.lock().await;
        let request = tonic::Request::new(stream::iter(vec![ChatRequest {
            prompt,
            temp_overrides: Default::default(),
        }]));

        match locked_client.chat_stream(request).await {
            Ok(response) => {
                response.into_inner()
                .map(|result| match result {
                    Ok(resp) => if resp.is_finished { Message::StreamFinished } else { Message::TokenReceived(resp.token) },
                    Err(e) => Message::ErrorOccurred(e.to_string()),
                })
                .boxed()
            }
            Err(e) => stream::iter(vec![Message::ErrorOccurred(e.to_string())]).boxed()
        }
    })
    .flatten()
}

pub fn stream_metrics(client: GrpcClient) -> impl Stream<Item = Message> {
    stream::once(async move {
        let mut locked_client = client.lock().await;
        let request = tonic::Request::new(Empty {});

        match locked_client.stream_metrics(request).await {
            Ok(response) => {
                response.into_inner()
                .map(|result| match result {
                    Ok(packet) => Message::MetricsReceived(packet),
                    Err(e) => Message::ErrorOccurred(format!("Metric Stream Error: {}", e)),
                })
                .boxed()
            }
            Err(e) => stream::iter(vec![Message::ErrorOccurred(format!("Metric Connect Error: {}", e))]).boxed()
        }
    })
    .flatten()
}