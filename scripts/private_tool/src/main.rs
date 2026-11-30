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

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    let mcp_url = take_url_flag(&mut args)
        .or_else(|| env::var("MCP_URL").ok())
        .unwrap_or_else(|| DEFAULT_MCP_URL.to_string());

    let cmd = args.first().map(String::as_str).unwrap_or("hello");
    match cmd {
        "hello" => cmd_hello(&mcp_url).await?,
        "get_rs" => {
            let name = args.get(1).context("usage: private_tool get_rs <name>")?;
            cmd_get_rs(&mcp_url, name).await?;
        }
        other => bail!("unknown command {other:?}; use: hello | get_rs <name>"),
    }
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

async fn cmd_hello(mcp_url: &str) -> Result<()> {
    eprintln!("connecting to {mcp_url}");
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(mcp_url.to_string()),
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
    println!("HELLO_RESULT={}", content_text(&hello));
    eprintln!("hello ok");
    let _ = client.cancel().await;
    Ok(())
}

async fn cmd_get_rs(mcp_url: &str, name: &str) -> Result<()> {
    eprintln!("connecting to {mcp_url}");
    let transport = StreamableHttpClientTransport::from_config(
        StreamableHttpClientTransportConfig::with_uri(mcp_url.to_string()),
    );
    let client = ClientConfig::default()
        .serve(transport)
        .await
        .context("failed to connect / initialize MCP client")?;

    let args: serde_json::Map<String, serde_json::Value> =
        serde_json::from_value(serde_json::json!({ "name": name })).unwrap();
    let result = client
        .call_tool(CallToolRequestParams::new("get_rs").with_arguments(args))
        .await
        .with_context(|| format!("tools/call get_rs name={name} failed"))?;
    if result.is_error == Some(true) {
        bail!("get_rs returned error: {}", content_text(&result));
    }
    let source = content_text(&result);
    if source.starts_with("error:") {
        bail!("{source}");
    }
    println!("RS_NAME={name}");
    println!("RS_SOURCE_BEGIN");
    print!("{source}");
    if !source.ends_with('\n') {
        println!();
    }
    println!("RS_SOURCE_END");
    eprintln!("get_rs ok name={name}");
    let _ = client.cancel().await;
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
