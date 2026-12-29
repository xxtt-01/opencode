# Project Context

OpenCode（fork 自 anomalyco/opencode，当前 v2.6.7）—— AI-powered development tool，Bun monorepo，桌面端为 Rust (Rune)。

## Glossary

*暂无新增术语，将在开发过程中逐步完善。*

## Key Facts

- 默认分支：`dev`；`origin` = xxtt-01/opencode（fork），`upstream` = anomalyco/opencode（官方，只读）
- 包管理：Bun 1.4.4
- 主要包：`packages/schema`、`packages/core`、`packages/protocol`、`packages/server`、`packages/client`、`packages/cli`、`packages/tui`、`packages/desktop`（Rust）、`packages/plugin`
- 开发：`bun dev`；检查：`bun run check`（lint + typecheck，需在对应 package 目录下跑 typecheck）
- 测试不能从仓库根目录跑，需 `cd packages/<pkg> && bun run test`
