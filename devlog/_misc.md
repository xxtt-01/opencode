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

## 2026-12-29: 设计稿——项目级「显示的会话」时间窗 + 底部折叠区展开滚动
- **文件:** `docs/design/sidebar-sessions-to-show.md`、`CONTEXT.md`、`devlog/_misc.md`
- **原因:** 用户确认需要真正的「只隐藏早于 X 的会话」能力（按年龄筛选），并反馈底部「已隐藏」展开后内容不可见。
- **决策:**
  - 采用项目级持久时间窗（`settings.v3.navigation.projectShow`，默认全部），复用已有 `navigation.setting.show.*` 翻译。
  - 保护名单：选中/置顶/运行中/有运行中子会话/审批/提问/未读/失败始终显示；只过滤空闲且超龄的会话。
  - 项目分组不因过滤消失；显示可点击的「已隐藏 N 个更早的会话」摘要行，临时展开状态存内存 `NavState.show_older`。
  - 展开滚动 bug 通用修复：折叠标题展开时把新内容滚入视口。
  - 上游策略：先提 bug issue + feature issue 两个聚焦 issue，经用户逐条同意后才提交；feature 等 design approval 再开 PR。
- **评审修正:** `base_count` 需计入被时间过滤的根会话，避免全部过滤时 `empty` 误判为空态吞掉分组；`show_older` 通过 `NEW_NAV` slot 版本失效缓存；`older_count` 只统计本应 Active 的根会话；`now_min` 分钟级缓存戳已覆盖超龄重算。
- **影响范围:** 仅设计文档与术语表；尚未写代码。
- **后续（已提交上游 issue）:**
  - bug issue: https://github.com/anomalyco/opencode/issues/77109 （`desktop: expanding Hidden at the bottom of the sidebar doesn't reveal its rows`）
  - feature issue: https://github.com/anomalyco/opencode/issues/77110 （`[FEATURE]: Per-project "Sessions to show" time filter in the desktop sidebar`）
  - 提交前已完成两轮事实/模板/查重复核；用户同意后提交；本 commit 之后等待维护者反馈，暂不提 PR。
