# devlog — _misc

## 2026-12-29: 初始化 opencode fork 本地开发环境
- **文件:** `devlog/_misc.md`、`CONTEXT.md`、`docs/adr/.gitkeep`
- **原因:** 将官方 opencode 仓库 fork 并克隆到本地，用于后续开发优化。
- **决策:**
  - 重新 fork `anomalyco/opencode` → `xxtt-01/opencode`（旧 fork 已不存在）。
  - `origin` 指向 fork，`upstream` 指向官方仓库（push 已禁用）。
  - 通过 npm 全局安装 `bun@1.4.4`（需 `--allow-scripts=bun` 才能下载真实二进制）。
  - 执行 `bun install` 并信任 ast-grep、sharp、@parcel/watcher、@ibm/plex、workerd 的 postinstall。
- **影响范围:** 仅本地开发环境与 fork 的 `dev` 分支文档。
- **踩坑:** npm 11 默认拦截 postinstall，导致 bun.exe 只有 450 字节占位符。

## 2026-12-29: 调研侧边栏「全部隐藏」语义
- **文件:** `CONTEXT.md`、`devlog/_misc.md`
- **原因:** 用户反馈项目右键「全部隐藏 → 1 周」后整个项目分组从侧边栏消失，需确认功能语义。
- **结论:**
  - 「1 周」是隐藏时长（从点击时刻起算，到期 `show_expired` 自动恢复），不是按会话年龄过滤（旧版 ShowWindow / Sessions to show 已被 #71934 移除）。
  - 隐藏是会话级偏好（`session.preferences` 的 `hidden` / `hiddenUntil` / `hiddenUntilReply`），存 `opencode.global.dat`。
  - `view_model.rs` 的项目分组只从可见会话建桶，被隐藏会话进入底部默认折叠的「已隐藏」分组 → 全隐藏后项目分组头（含新建会话 `+`）消失。
  - 取消隐藏：展开「已隐藏」→ 会话右键「取消隐藏」；或主页打开项目 / 等定时到期。
  - 与「关闭项目」的 `closed` 集合、「自动归档」均无关。
- **代码位置:** `packages/desktop/apps/desktop/src/shell/view/sidebar/project_head.rs`、`shell/navigation/row_actions.rs`、`shell/navigation/view_model.rs`、`features/session-menu/src/preferences.rs`、`features/settings/src/new_navigation.rs`。
