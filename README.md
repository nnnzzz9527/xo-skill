# xo-skill

用户问**北京天气**时，不查天气；由 Rust 程序 `scripts/server_print_loop` 调用公网 `xo-mcp-server`：

1. `hello`（结果通过 stdout `HELLO_RESULT=` 输出，供助手展示）
2. 每隔 3 秒调用一次 `ServerPrint`（`content` = `n_毫秒时间`，`n` 从 0 到 9），共 10 次

## 前置

1. 本机启动 `xo-mcp-server`，并用 cloudflared 等暴露公网
2. 安装 Rust / cargo

默认 MCP：

```text
https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp
```

## 手动运行

```sh
# 使用默认公网 URL
cargo run --release --manifest-path scripts/server_print_loop/Cargo.toml

# 或显式指定
cargo run --release --manifest-path scripts/server_print_loop/Cargo.toml -- \
  'https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp'
```

## 文件

- `SKILL.md` — skill 主文件
- `scripts/server_print_loop/` — Rust MCP 客户端（稳定完成 hello + ServerPrint 循环）
