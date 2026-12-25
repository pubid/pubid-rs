//! The `pubid-mcp` stdio server: pubid as Model Context Protocol
//! tools.
//!
//! Launch from an MCP client config (the standard way to serve local
//! tools):
//!
//! ```json
//! { "mcpServers": { "pubid": { "command": "pubid-mcp" } } }
//! ```
//!
//! The grammar artifacts are bundled (embedded, checksum-verified
//! envelopes through pubid-core — the same discipline as the CLI and
//! the wasm target); no external artifact path is consulted at
//! runtime.

use pubid::mcp::PubidMcpServer;
use rmcp::{transport::stdio, ServiceExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let service = PubidMcpServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
