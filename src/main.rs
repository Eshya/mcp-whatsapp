use anyhow::Result;
use lazy_static::lazy_static;
use mcp_core::{
    server::Server,
    transport::ServerSseTransport,
    types::ServerCapabilities,
};
use mcp_core_macros::tool;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, warn};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use qrcode::QrCode;
use image::{Luma, ImageBuffer};
use reqwest::Client;
use serde_json::json;

const SESSION_FILENAME: &str = "whatsapp_session.json";

fn get_whatsapp_api_base_url() -> String {
    let host = env::var("WHATSAPP_API_HOST").unwrap_or_else(|_| "localhost".to_string());
    let port = env::var("WHATSAPP_API_PORT").unwrap_or_else(|_| "8060".to_string());
    format!("http://{}:{}", host, port)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WhatsAppAPIStatus {
    isConnected: bool,
    phoneNumber: String,
    qrcode: String,
    needRestart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ReceivedMessage {
    id: String,
    from: String,
    message: String,
    timestamp: DateTime<Utc>,
    #[serde(rename = "type")]
    message_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MessagesResponse {
    status: String,
    data: Vec<ReceivedMessage>,
    count: usize,
}

#[derive(Debug, Clone)]
struct WhatsAppService {
    is_connected: bool,
    phone_number: String,
    qr_code: String,
    messages: Arc<Mutex<HashMap<String, String>>>,
    http_client: Client,
}

impl WhatsAppService {
    pub fn new() -> Self {
        Self {
            is_connected: false,
            phone_number: String::new(),
            qr_code: String::new(),
            messages: Arc::new(Mutex::new(HashMap::new())),
            http_client: Client::new(),
        }
    }

    async fn get_whatsapp_api_status(&self) -> Result<WhatsAppAPIStatus> {
        let response = self.http_client
            .get(&format!("{}/status", get_whatsapp_api_base_url()))
            .send()
            .await?;
        let status: WhatsAppAPIStatus = response.json().await?;
        Ok(status)
    }

    pub async fn connect(&mut self) -> Result<String> {
        info!("Connecting to WhatsApp Web via API...");
        match self.get_whatsapp_api_status().await {
            Ok(api_status) => {
                if api_status.isConnected {
                    self.is_connected = true;
                    self.phone_number = api_status.phoneNumber;
                    Ok(format!("✅ Already connected to WhatsApp! Phone: {}", self.phone_number))
                } else if !api_status.qrcode.is_empty() {
                    self.qr_code = api_status.qrcode.clone();
                    
                    // Generate QR code image
                    let qr_code = QrCode::new(&self.qr_code)?;
                    let image_buffer = qr_code.render::<Luma<u8>>().build();
                    let image: ImageBuffer<Luma<u8>, Vec<u8>> = ImageBuffer::from_raw(
                        image_buffer.width() as u32,
                        image_buffer.height() as u32,
                        image_buffer.into_vec()
                    ).ok_or_else(|| anyhow::anyhow!("Failed to create image buffer"))?;
                    
                    image.save("login_qr.png")?;
                    
                    Ok(format!("✅ New connection started. Please scan the QR code to authenticate. 📱 QR Code saved to: login_qr.png Please scan this QR code with your WhatsApp mobile app to complete the connection."))
                } else {
                    Ok("WhatsApp service needs to be restarted. Please restart the WhatsApp API service.".to_string())
                }
            }
            Err(e) => {
                warn!("Failed to connect to WhatsApp API: {}", e);
                Err(anyhow::anyhow!("Failed to connect to WhatsApp API: {}", e))
            }
        }
    }

    pub async fn authenticate(&self) -> Result<String> {
        info!("Authenticating WhatsApp session...");
        
        // Check if already connected
        match self.get_whatsapp_api_status().await {
            Ok(api_status) => {
                if api_status.isConnected {
                    Ok("✅ WhatsApp session is already authenticated and connected!".to_string())
                } else {
                    Ok("❌ WhatsApp session is not authenticated. Please scan the QR code first.".to_string())
                }
            }
            Err(e) => {
                Err(anyhow::anyhow!("Failed to check authentication status: {}", e))
            }
        }
    }

    pub async fn send_message(&self, phone_number: &str, message: &str) -> Result<String> {
        if !self.is_connected {
            return Err(anyhow::anyhow!("Not connected to WhatsApp. Please connect first."));
        }

        info!("Sending message to {}: {}", phone_number, message);
        
        // Send message via WhatsApp API
        let response = self.http_client
            .post(&format!("{}/message", get_whatsapp_api_base_url()))
            .form(&[("phoneNumber", phone_number), ("message", message)])
            .send()
            .await?;
        
        if response.status().is_success() {
        // Store message in history
            let message_id = Uuid::new_v4().to_string();
            let messages_arc = self.messages.clone();
            {
                let mut messages = messages_arc.lock().unwrap();
                messages.insert(message_id.clone(), format!("To {}: {}", phone_number, message));
            }
        
        Ok(format!("Message sent successfully to {}", phone_number))
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            Err(anyhow::anyhow!("Failed to send message: {}", error_text))
        }
    }

    pub async fn disconnect(&self) -> Result<String> {
        info!("Disconnecting from WhatsApp...");
        
        // Logout via WhatsApp API
        let response = self.http_client
            .post(&format!("{}/logout", get_whatsapp_api_base_url()))
            .send()
            .await?;
        
        if response.status().is_success() {
            Ok("✅ Successfully disconnected from WhatsApp!".to_string())
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            Err(anyhow::anyhow!("Failed to logout: {}", error_text))
        }
    }

    pub async fn get_received_messages(&self) -> Result<Vec<ReceivedMessage>> {
        info!("Fetching received messages...");
        
        let response = self.http_client
            .get(&format!("{}/messages", get_whatsapp_api_base_url()))
            .send()
            .await?;
        
        if response.status().is_success() {
            let messages_response: MessagesResponse = response.json().await?;
            Ok(messages_response.data)
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            Err(anyhow::anyhow!("Failed to fetch messages: {}", error_text))
        }
    }

    pub async fn clear_received_messages(&self) -> Result<String> {
        info!("Clearing received messages...");
        
        let response = self.http_client
            .delete(&format!("{}/messages", get_whatsapp_api_base_url()))
            .send()
            .await?;
        
        if response.status().is_success() {
            Ok("✅ All received messages cleared successfully!".to_string())
        } else {
            let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            Err(anyhow::anyhow!("Failed to clear messages: {}", error_text))
        }
    }
}

lazy_static! {
    static ref WHATSAPP_SERVICE: Arc<Mutex<WhatsAppService>> = Arc::new(Mutex::new(WhatsAppService::new()));
}

#[tool]
async fn connect_whatsapp() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let mut service = service_arc.lock().unwrap().clone();
    let result = service.connect().await;
    drop(service);
    
    if let Ok(ref message) = result {
        // Update the service state
        let mut service = service_arc.lock().unwrap();
        service.is_connected = true;
        service.phone_number = service.phone_number.clone();
        service.qr_code = service.qr_code.clone();
    }
    
    result
}

#[tool]
async fn authenticate_whatsapp() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    service.authenticate().await
}

#[tool]
async fn send_whatsapp_message(phone_number: String, message: String) -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    service.send_message(&phone_number, &message).await
}

#[tool]
async fn disconnect_whatsapp() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    let result = service.disconnect().await;
    
    if result.is_ok() {
        // Update the service state
        let mut service = service_arc.lock().unwrap();
        service.is_connected = false;
        service.phone_number.clear();
        service.qr_code.clear();
    }
    
    result
}

#[tool]
async fn get_whatsapp_messages() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    let messages = service.get_received_messages().await?;
    
    if messages.is_empty() {
        Ok("No messages received yet.".to_string())
    } else {
        let mut result = format!("📱 Received {} messages:\n\n", messages.len());
        for (i, msg) in messages.iter().enumerate() {
            result.push_str(&format!("{}. From: {}\n", i + 1, msg.from));
            result.push_str(&format!("   Message: {}\n", msg.message));
            result.push_str(&format!("   Type: {}\n", msg.message_type));
            result.push_str(&format!("   Time: {}\n\n", msg.timestamp.format("%Y-%m-%d %H:%M:%S")));
        }
        Ok(result)
    }
}

#[tool]
async fn clear_whatsapp_messages() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    service.clear_received_messages().await
}

#[tool]
async fn stream_whatsapp_messages() -> Result<String> {
    let service_arc = WHATSAPP_SERVICE.clone();
    let service = service_arc.lock().unwrap().clone();
    
    // For now, return a message about the streaming endpoint
    // In a real implementation, this would establish a streaming connection
    Ok("🔄 Message streaming is available at the WhatsApp API endpoint /messages/stream. You can connect to it to receive real-time message updates.".to_string())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    // Get host and port from environment variables with defaults
    let host = env::var("MCP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("MCP_PORT")
        .unwrap_or_else(|_| "3002".to_string())
        .parse::<u16>()
        .expect("MCP_PORT must be a valid port number");
    
    let mcp_server_protocol = Server::builder("whatsapp-mcp".to_string(), "1.0".to_string())
        .capabilities(ServerCapabilities {
            tools: Some(json!({
                "listChanged": false,
            })),
            ..Default::default()
        })
        .register_tool(ConnectWhatsapp::tool(), ConnectWhatsapp::call())
        .register_tool(AuthenticateWhatsapp::tool(), AuthenticateWhatsapp::call())
        .register_tool(SendWhatsappMessage::tool(), SendWhatsappMessage::call())
        .register_tool(DisconnectWhatsapp::tool(), DisconnectWhatsapp::call())
        .register_tool(GetWhatsappMessages::tool(), GetWhatsappMessages::call())
        .register_tool(ClearWhatsappMessages::tool(), ClearWhatsappMessages::call())
        .register_tool(StreamWhatsappMessages::tool(), StreamWhatsappMessages::call())
        .build();

    let mcp_server_transport =
        ServerSseTransport::new(host.clone(), port, mcp_server_protocol);

    info!("Starting MCP WhatsApp Server on {}:{}", host, port);
    info!("Available tools:");
    info!("- ConnectWhatsapp: Connect to WhatsApp Web");
    info!("- AuthenticateWhatsapp: Authenticate WhatsApp session");
    info!("- SendWhatsappMessage: Send messages to phone numbers");
    info!("- DisconnectWhatsapp: Disconnect from WhatsApp Web");
    info!("- GetWhatsappMessages: Get received messages");
    info!("- ClearWhatsappMessages: Clear received messages");
    info!("- StreamWhatsappMessages: Stream messages in real-time");

    // Start the server and keep it running
    Server::start(mcp_server_transport).await?;
    
    info!("Shutting down MCP WhatsApp Server...");
    Ok(())
} 