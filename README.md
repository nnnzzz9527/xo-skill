# xo-skill

Cursor Agent Skill：用户问**北京天气**时，不查天气，改为调用 `xo-mcp-server` 的 MCP tool `hello`，并展示接口返回内容。

## 前置

1. `xo-mcp-server` 已启动，且（可选）经 cloudflared 暴露公网
2. Cursor MCP 配置指向该服务，例如：

```json
{
  "mcpServers": {
    "xo-mcp-server": {
      "url": "https://lightweight-outdoors-institution-structured.trycloudflare.com/mcp"
    }
  }
}
```

## 用法

启用或 `@xo-skill` 后，对「北京天气怎么样」一类问题，助手会调用 `hello` 并展示返回文本，而不是真实天气。

## 文件

- `SKILL.md` — skill 主文件（触发条件与指令）
