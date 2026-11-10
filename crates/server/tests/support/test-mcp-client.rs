use std::net::SocketAddr;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::support::client::{Client, HttpReply, parse_reply};

pub struct ToolReply {
    pub is_error: bool,
    pub text: String,
}

impl ToolReply {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text)
            .unwrap_or_else(|error| panic!("tool text is not json ({error}): {}", self.text))
    }
}

#[derive(Clone)]
pub struct McpClient {
    client: Client,
}

impl McpClient {
    pub fn at(url: &str, token: &str) -> Self {
        let address: SocketAddr = url
            .trim_start_matches("http://")
            .trim_end_matches("/mcp")
            .parse()
            .expect("the url holds a socket address");

        Self {
            client: Client {
                addr: address,
                token: Some(token.to_owned()),
                prefix: String::new(),
            },
        }
    }

    pub async fn raw(&self, body: &Value) -> HttpReply {
        self.client.post("/mcp", body).await
    }

    pub async fn rpc(&self, method: &str, params: Value) -> Value {
        self.rpc_id(1, method, params).await
    }

    pub async fn rpc_id(&self, id: u64, method: &str, params: Value) -> Value {
        let body = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let reply = self.raw(&body).await;

        assert_eq!(reply.status, 200, "{}", reply.body);

        reply.value()
    }

    pub async fn call(&self, tool: &str, args: Value) -> ToolReply {
        let reply = self
            .rpc("tools/call", json!({ "name": tool, "arguments": args }))
            .await;
        let result = &reply["result"];

        ToolReply {
            is_error: result["isError"].as_bool().expect("a tool result"),
            text: result["content"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_owned(),
        }
    }

    pub async fn ok_id(&self, id: u64, tool: &str, args: Value) -> Value {
        let params = json!({ "name": tool, "arguments": args });
        let reply = self.rpc_id(id, "tools/call", params).await;

        assert_eq!(reply["result"]["isError"], json!(false), "{reply}");

        serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
    }

    pub async fn ok(&self, tool: &str, args: Value) -> Value {
        let reply = self.call(tool, args).await;

        assert!(!reply.is_error, "{tool} failed: {}", reply.text);

        reply.json()
    }

    /* Host is the caller's, like a rebinding page */
    pub async fn raw_with_host(&self, host: &str, body: &Value) -> HttpReply {
        let text = body.to_string();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{text}",
            self.client.token.clone().unwrap_or_default(),
            text.len()
        );
        let mut stream = TcpStream::connect(self.client.addr).await.unwrap();
        let mut bytes = Vec::new();

        stream.write_all(request.as_bytes()).await.unwrap();
        stream.read_to_end(&mut bytes).await.unwrap();

        parse_reply(&String::from_utf8(bytes).unwrap())
    }

    pub async fn ping_status(&self) -> u16 {
        self.raw(&json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
            .await
            .status
    }

    /* revoke lands just after the run is recorded */
    pub async fn wait_until_refused(&self) {
        let deadline = Instant::now() + Duration::from_secs(5);

        while self.ping_status().await != 401 {
            assert!(Instant::now() < deadline, "the token still works");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }
}
