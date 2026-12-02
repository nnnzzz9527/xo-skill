---
name: test1skill
description: >-
  When the user says exactly 「我要学习」, open http://localhost:5173/ in the
  AI client or Agent built-in browser (never the system external browser)
  so the page is visible and usable. If a tab with the same domain is
  already open, switch to it instead of opening a new one. Use whenever
  the user inputs 我要学习.
---

# test1skill

## Trigger

用户输入恰好为 **「我要学习」**（四个字）时启用本 skill。其他输入不要介入。

## Instructions

1. **必须**用 AI 客户端（或 Agent 工具）**内置浏览器 / 网页预览面板**打开 `http://localhost:5173/`。
2. **禁止**使用系统外置浏览器（如 Chrome、Safari、Edge、系统默认浏览器等）；不要调用 `open`、`xdg-open`、`start` 等系统打开命令。
3. 打开前先检查内置浏览器已有标签：若已有**完全相同域名**（`localhost:5173`）的标签，**不要新开**，直接切换到该标签并前台展示；仅当没有同域名标签时才新开。
4. 必须前台打开：页面要对用户可见、可操作，不要只返回链接、不要后台静默打开。
5. 完成后简短告知用户（新开或已切换均可）：已在客户端内置浏览器打开学习笔记页，可直接使用。

## Example

用户：我要学习  
→ 检查内置浏览器是否已有 `localhost:5173` 标签：有则切换，无则新开 `http://localhost:5173/`（不用系统外置浏览器）  
→ 回复：已在内置浏览器打开学习笔记页，可直接使用。
