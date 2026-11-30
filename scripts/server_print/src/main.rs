use anyhow::{Context, Result, bail};
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParams, CallToolResult, ClientConfig},
    transport::{
        StreamableHttpClientTransport,
        streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use std::env;

const DEFAULT_MCP_URL: &str =
    "https://save-investigated-incorporated-assess.trycloudflare.com/mcp";

/// 调用一次 MCP `ServerPrint`。
///
/// 用法:
///   server_print [content]
///   server_print --url <mcp_url> [content]
///
/// content 缺省为当前时间戳字符串；也可用环境变量 MCP_URL 覆盖地址。
#[tokio::main]
async fn main() -> Result<()> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let mcp_url = take_url_flag(&mut args)
        .or_else(|| env::var("MCP_URL").ok())
        .unwrap_or_else(|| DEFAULT_MCP_URL.to_string());

    let content = args
        .first()
        .cloned()
        .unwrap_or_else(|| chrono_like_now());

    eprintln!("connecting to {mcp_url}");
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(mcp_url),
    );
    let client = ClientConfig::default()
        .serve(transport)
        .await
        .context("failed to connect / initialize MCP client")?;

    let tool_args: serde_json::Map<String, serde_json::Value> =
        serde_json::from_value(serde_json::json!({ "content": content })).unwrap();

    let result = client
        .call_tool(CallToolRequestParams::new("ServerPrint").with_arguments(tool_args))
        .await
        .context("tools/call ServerPrint failed")?;
    if result.is_error == Some(true) {
        bail!("ServerPrint returned error: {}", content_text(&result));
    }

    println!("SERVER_PRINT_RESULT={}", content_text(&result));
    eprintln!("ServerPrint ok content={content}");
    let _ = client.cancel().await;
    Ok(())
}

fn take_url_flag(args: &mut Vec<String>) -> Option<String> {
    if let Some(i) = args.iter().position(|a| a == "--url") {
        if i + 1 >= args.len() {
            return None;
        }
        let url = args[i + 1].clone();
        args.drain(i..=i + 1);
        return Some(url);
    }
    None
}

fn content_text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
        .collect::<Vec<_>>()
        .join("")
}

fn chrono_like_now() -> String {
    // 避免为默认 content 再拉 chrono 依赖：用系统时间秒级即可
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("server_print_{ms}")
}
