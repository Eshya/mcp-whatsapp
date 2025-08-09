# MCP WhatsApp Server

A Model Context Protocol (MCP) server implementation in Rust that provides **real WhatsApp functionality** through MCP tools. This server allows AI assistants and other MCP clients to interact with WhatsApp for sending messages, checking status, and managing authentication using the [whatsappweb-rs](https://github.com/wiomoc/whatsappweb-rs) library.

## Features

- **Real WhatsApp Integration**: Uses whatsappweb-rs library for actual WhatsApp Web API
- **Send WhatsApp Messages**: Send real text messages to phone numbers
- **Receive Messages**: Get real-time messages from other users
- **Get Connection Status**: Check if WhatsApp is connected and get phone number
- **QR Code Authentication**: Connect to WhatsApp Web with QR code scanning
- **Message History**: View history of sent and received messages
- **Disconnect Functionality**: Safely disconnect from WhatsApp Web

## Prerequisites

- Rust 1.70 or later
- Cargo package manager
- WhatsApp account for QR code authentication

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd mcp-whatsapp-server
```

2. Build the project:
```bash
cargo build --release
```

3. Run the server:
```bash
cargo run --release
```

The server will start on `127.0.0.1:3002` with SSE (Server-Sent Events) transport.

## Configuration

The server can be configured using environment variables:

### Environment Variables

- `MCP_HOST`: The host address to bind to (default: `127.0.0.1`)
- `MCP_PORT`: The port number to listen on (default: `3002`)

### Examples

```bash
# Use default settings
cargo run

# Custom host and port
MCP_HOST=0.0.0.0 MCP_PORT=8080 cargo run

# Using export for persistent settings
export MCP_HOST=0.0.0.0
export MCP_PORT=8080
cargo run
```

## Available MCP Tools

### 1. ConnectWhatsApp
Connect to WhatsApp Web (requires QR code scan).

**Example:**
```json
{
  "name": "ConnectWhatsApp",
  "arguments": {}
}
```

**Note:** After calling this tool, you'll need to scan the QR code with your WhatsApp mobile app to complete the connection.

### 2. SendWhatsAppMessage
Send a real WhatsApp message to a phone number.

**Parameters:**
- `phone_number`: The phone number to send the message to (format: +1234567890)
- `message`: The message content to send

**Example:**
```json
{
  "name": "SendWhatsAppMessage",
  "arguments": {
    "phone_number": "+1234567890",
    "message": "Hello from MCP!"
  }
}
```

### 3. GetWhatsAppStatus
Get the current WhatsApp connection status.

**Example:**
```json
{
  "name": "GetWhatsAppStatus",
  "arguments": {}
}
```

### 4. DisconnectWhatsApp
Disconnect from WhatsApp Web.

**Example:**
```json
{
  "name": "DisconnectWhatsApp",
  "arguments": {}
}
```

### 5. GetMessageHistory
Get the history of sent and received WhatsApp messages.

**Example:**
```json
{
  "name": "GetMessageHistory",
  "arguments": {}
}
```

### 6. GetReceivedMessages
Get messages received from other users.

**Example:**
```json
{
  "name": "GetReceivedMessages",
  "arguments": {}
}
```

## Usage with MCP Clients

### Connecting with an MCP Client

The server uses SSE transport and can be connected to by MCP clients:

```bash
# Example connection string
mcp://127.0.0.1:3002
```

### Integration with AI Assistants

This MCP server can be integrated with AI assistants that support MCP, such as:

- Claude Desktop
- Other MCP-compatible clients

The AI assistant can then use the WhatsApp tools to:
- Send real messages to contacts
- Check connection status
- Manage authentication via QR code
- View message history
- Receive real-time messages

## Architecture

### Core Components

1. **WhatsAppService**: Manages the global state of WhatsApp connection and messages using whatsappweb-rs
2. **MCP Tools**: Individual tool implementations for each WhatsApp operation
3. **SSE Transport**: Server-Sent Events transport for real-time communication
4. **State Management**: Thread-safe state management using Arc<Mutex<>> for shared state
5. **Message Streaming**: Real-time message reception using whatsappweb-rs message streams

### Data Structures

- **WhatsAppStatus**: Tracks connection state, phone number, QR code, and error status
- **WhatsAppMessage**: Represents individual messages with ID, from/to, content, timestamp, and status
- **MessageStatus**: Enum for message delivery status (Sent, Delivered, Read, Failed)

## Development

### Adding New Tools

To add a new MCP tool:

1. Create a new async function with the `#[tool]` macro
2. Register the tool in the main function
3. Implement the tool logic using the WhatsAppService

Example:
```rust
#[tool(
    name = "NewTool",
    description = "Description of the new tool",
    params(param1 = "Description of parameter")
)]
async fn new_tool(param1: String) -> Result<ToolResponseContent> {
    let service = WHATSAPP_SERVICE.lock().unwrap();
    // Tool implementation using service
    Ok(tool_text_content!("Tool result"))
}
```

### State Management

The server uses a global `WhatsAppService` instance to manage state across all tools. This ensures consistency and allows tools to share data.

## Current Features

This implementation provides real WhatsApp functionality:

1. **Real WhatsApp Integration**: Uses whatsappweb-rs library for actual WhatsApp Web API
2. **Message Sending**: Send real messages to phone numbers
3. **Message Reception**: Receive real-time messages from other users
4. **Connection Management**: Connect/disconnect from WhatsApp Web
5. **Message History**: Track sent and received messages
6. **Error Handling**: Proper error handling for connection and message operations

## Future Enhancements

To make this a production-ready WhatsApp MCP server:

1. **Database Persistence**: Add database storage for messages and state
2. **Enhanced Error Handling**: Implement comprehensive error handling and validation
3. **Web Interface**: Add a web interface for easier management
4. **Message Templates**: Support for message templates and media messages
5. **Contact Management**: Add tools for managing contacts and groups
6. **Message Scheduling**: Add support for scheduled messages
7. **Message Status Tracking**: Track message delivery and read status
8. **Media Messages**: Support for sending images, audio, and documents

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Based on the [whatsappweb-rs](https://github.com/wiomoc/whatsappweb-rs) library for real WhatsApp functionality
- Uses the MCP (Model Context Protocol) specification
- Inspired by the rig-mcp-server implementation 