//! Client of the MCP server of the app itself, for the providers whose tools the app runs instead of
//! letting them connect to it.

use std::collections::HashMap;

use rmcp::{
    RoleClient, ServiceExt,
    model::{CallToolRequestParams, JsonObject, Tool},
    service::RunningService,
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};

use crate::mcp::{CONVERSATION_HEADER, Endpoint};

pub(crate) struct ToolClient(RunningService<RoleClient, ()>);

impl ToolClient {
    /// Connects to the server at `endpoint`, on behalf of `conversation`.
    pub(crate) async fn connect(endpoint: &Endpoint, conversation: u32) -> Result<Self, String> {
        // Not the shared client: its timeouts would end the calls that wait for the user, and a
        // proxy must not get what goes to this computer
        let client = reqwest::Client::builder()
            .no_proxy()
            .build()
            .map_err(|e| e.to_string())?;
        let headers = HashMap::from([(
            CONVERSATION_HEADER.parse().expect("Valid header name"),
            conversation.into(),
        )]);
        let config = StreamableHttpClientTransportConfig::with_uri(endpoint.url.as_str())
            .auth_header(endpoint.token.as_str())
            .custom_headers(headers);
        ().serve(StreamableHttpClientTransport::with_client(client, config))
            .await
            .map(Self)
            .map_err(|e| e.to_string())
    }

    pub(crate) async fn tools(&self) -> Result<Vec<Tool>, String> {
        self.0.list_all_tools().await.map_err(|e| e.to_string())
    }

    /// Calls the tool `name`: the text it returns, an error if it fails.
    pub(crate) async fn call(
        &self,
        name: String,
        arguments: Option<JsonObject>,
    ) -> Result<String, String> {
        let mut params = CallToolRequestParams::new(name);
        params.arguments = arguments;
        let result = self.0.call_tool(params).await.map_err(|e| e.to_string())?;
        let text = result
            .content
            .iter()
            .filter_map(|content| content.as_text())
            .map(|content| content.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if result.is_error == Some(true) {
            Err(text)
        } else {
            Ok(text)
        }
    }
}
