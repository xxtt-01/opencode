# Project Context

OpenCode（fork 自 anomalyco/opencode，当前 v2.6.7）—— AI-powered development tool，Bun monorepo，桌面端为 Rust (Rune)。

## Glossary

- **隐藏 (Hide)**：会话级偏好（不是项目级）。把单个会话从常规列表移到侧边栏底部的「已隐藏」分组。选项：1 小时 / 4 小时 / 1 天 / 1 周（从点击时刻起算，到期自动恢复）、收到回复前（下次回复时回来并标未读）、永久（只能手动取消隐藏）。
- **全部隐藏 (Hide all)**：项目分组标题右键菜单的操作，对**当前该项目下所有可见会话**逐个套用上述隐藏选项。语义是「把全部会话隐藏一段时间」，不是「隐藏多久以前的会话」。
- **已隐藏 (Hidden section)**：侧边栏底部的分组，默认折叠；保存被隐藏的会话，可右键「取消隐藏」。
- **关闭项目 (Close project)**：项目右键菜单的「关闭」，关闭该项目所有标签页并将其移出侧边栏，直到再次使用（主页打开或在项目分组菜单的「打开项目」子菜单中恢复）。与「隐藏」是两套独立机制。
- **自动归档 (Auto-archive)**：无活动满 7/30 天的会话被归档（已打开的会话不归档），归档会话不出现在列表。与「隐藏」无关。
- **显示的会话 (Sessions to show)**：本 fork 设计中的**项目级持久时间窗**（全部 / 最近 24 小时 / 最近 7 天 / 最近 30 天），按项目把空闲旧会话从 Recent 列表过滤掉。它是显示过滤，不是 Hide：不写 `session.preferences`、不进「已隐藏」分组、不改会话状态。
- **受保护会话 (protected sessions)**：不受时间窗过滤的会话——当前选中、置顶、运行中（或有运行中子会话）、需要处理（审批/提问/未读/失败）。
- **旧会话摘要行 (older sessions summary row)**：项目分组内显示在普通会话之后的弱化可点击行「已隐藏 N 个更早的会话」；默认折叠，点击可在组内临时展开/收起被时间窗过滤的会话。项目分组永不因过滤而消失。
- **展开滚动 (expand scroll)**：折叠分区标题展开时，若新行落在视口外，列表自动滚动把展开内容带入视口（「已隐藏」位于底部时必现的问题）。

## Key Facts

- 默认分支：`dev`；`origin` = xxtt-01/opencode（fork），`upstream` = anomalyco/opencode（官方，只读）
- 包管理：Bun 1.4.4
- 主要包：`packages/schema`、`packages/core`、`packages/protocol`、`packages/server`、`packages/client`、`packages/cli`、`packages/tui`、`packages/desktop`（Rust）、`packages/plugin`
- 开发：`bun dev`；检查：`bun run check`（lint + typecheck，需在对应 package 目录下跑 typecheck）
- 测试不能从仓库根目录跑，需 `cd packages/<pkg> && bun run test`
