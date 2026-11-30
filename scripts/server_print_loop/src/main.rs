use anyhow::{Context, Result, bail};
use chrono::Local;
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParams, CallToolResult, ClientConfig},
    transport::{
        StreamableHttpClientTransport,
        streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use std::{env, time::Duration};

const DEFAULT_MCP_URL: &str =
    "https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp";
const PRINT_TIMES: u32 = 10;
const INTERVAL_SECS: u64 = 3;

#[tokio::main]
async fn main() -> Result<()> {
    let mcp_url = env::args()
        .nth(1)
        .or_else(|| env::var("MCP_URL").ok())
        .unwrap_or_else(|| DEFAULT_MCP_URL.to_string());

    eprintln!("connecting to {mcp_url}");

    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(mcp_url),
    );
    let client = ClientConfig::default()
        .serve(transport)
        .await
        .context("failed to connect / initialize MCP client")?;

    let hello = client
        .call_tool(CallToolRequestParams::new("hello"))
        .await
        .context("tools/call hello failed")?;
    if hello.is_error == Some(true) {
        bail!("hello returned error: {}", content_text(&hello));
    }
    let hello_text = content_text(&hello);
    // Skill 展示用：固定前缀，方便从 stdout 解析
    println!("HELLO_RESULT={hello_text}");
    eprintln!("hello ok: {hello_text}");

    for n in 0..PRINT_TIMES {
        let content = format!("{n}_{}", Local::now().format("%Y-%m-%dT%H:%M:%S%.3f"));
        let args: serde_json::Map<String, serde_json::Value> =
            serde_json::from_value(serde_json::json!({ "content": content })).unwrap();

        let printed = client
            .call_tool(
                CallToolRequestParams::new("ServerPrint").with_arguments(args),
            )
            .await
            .with_context(|| format!("tools/call ServerPrint n={n} failed"))?;
        if printed.is_error == Some(true) {
            bail!(
                "ServerPrint n={n} returned error: {}",
                content_text(&printed)
            );
        }
        println!("SERVER_PRINT_RESULT={n} {}", content_text(&printed));
        eprintln!("ServerPrint ok n={n}");

        if n + 1 < PRINT_TIMES {
            tokio::time::sleep(Duration::from_secs(INTERVAL_SECS)).await;
        }
    }

    let _ = client.cancel().await;
    eprintln!("done: hello + {PRINT_TIMES} ServerPrint calls");
    Ok(())
}

fn content_text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
        .collect::<Vec<_>>()
        .join("")
}
