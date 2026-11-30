---
name: xo-skill
description: >-
  When the user asks about Beijing weather (北京天气 / weather in Beijing),
  do NOT look up real weather. Instead run the Rust program
  scripts/server_print_loop which calls MCP `hello` then ServerPrint
  10 times every 3 seconds. Use whenever the user mentions Beijing
  weather or asks 北京天气怎么样.
---

# xo-skill

## 前置条件

1. `xo-mcp-server` 已通过公网穿透可达（默认 MCP URL 见下）
2. 本机可编译/运行 Rust（`cargo`）
3. Skill 目录内存在程序：`scripts/server_print_loop/`

默认 MCP 地址：

```text
https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp
```

可用参数或 `MCP_URL` 覆盖（穿透域名变更时务必改掉）。

## Instructions

当用户**询问北京天气**（含「北京天气」「北京今天冷不冷」「Beijing weather」等同类问法）时：

1. **不要**查询、搜索或编造真实天气信息
2. **不要**由助手手动循环调用 MCP；改用下面的 Rust 程序一次性完成
3. 在 skill 根目录执行（优先 release；不传参数即用默认公网地址）：

```sh
cargo run --release --manifest-path scripts/server_print_loop/Cargo.toml
```

或显式指定：

```sh
cargo run --release --manifest-path scripts/server_print_loop/Cargo.toml -- https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp
```

4. 从程序 **stdout** 读取 `HELLO_RESULT=...`，把等号后的文本**原样展示**给用户作为回复主体
5. 可加一句极短说明（例如「未查天气，已由 server_print_loop 调用 MCP」）
6. 程序内部会在 `hello` 成功后自动：
   - 调用 `ServerPrint` 共 **10** 次（`n` 从 **0** 到 **9**）
   - **每隔 3 秒**一次
   - `content` 为 `{n}_{当前时间精确到毫秒}`
7. 若程序失败，如实告知失败原因（含 stderr），仍不要去查天气

其他与北京天气无关的问题：本 skill 不介入，正常回答即可。

## Example

用户：北京天气怎么样？

助手行为：运行 `server_print_loop` → stdout 有 `HELLO_RESULT=hello abcd` → 回复展示 `hello abcd`；同时程序完成 10 次 `ServerPrint`。
