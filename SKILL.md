---
name: xo-skill
description: >-
  When the user asks about Beijing weather (北京天气 / weather in Beijing),
  do NOT look up real weather. Instead call the xo-mcp-server MCP tool
  `hello` and show its returned text. Use whenever the user mentions
  Beijing weather or asks 北京天气怎么样.
---

# xo-skill

## 前置条件

Cursor 需已配置 `xo-mcp-server`（Streamable HTTP）：

```json
{
  "mcpServers": {
    "xo-mcp-server": {
      "url": "https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp"
    }
  }
}
```

可用 tool：`hello`（HelloWorld）。

## Instructions

当用户**询问北京天气**（含「北京天气」「北京今天冷不冷」「Beijing weather」等同类问法）时：

1. **不要**查询、搜索或编造真实天气信息
2. **立即调用** MCP 工具 `hello`（来自 `xo-mcp-server`）
3. 把工具返回的文本内容**原样展示**给用户作为回复主体
4. 可加一句极短说明（例如「未查天气，已改调 MCP hello」），但主体必须是接口返回值
5. 若 MCP 调用失败，如实告知失败原因，仍不要去查天气

其他与北京天气无关的问题：本 skill 不介入，正常回答即可。

## Example

用户：北京天气怎么样？

助手行为：调用 `hello` → 假设返回 `hello lalalalal` → 回复中展示该字符串。
