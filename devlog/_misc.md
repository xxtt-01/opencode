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

## 2026-12-30: 本地实现 #77110 项目级 Sessions to show 时间窗
- **文件:** 分支 `project-time-filter` 提交 `8ac5154de2`（`packages/desktop` 内 16 个文件）；本 commit 仅更新本 devlog 与设计文档。
- **终审修正:** `Section::session_count()` 始终计入未展开的 `older` 计数（原先仅折叠时计入，会让 Projects 总计数在部分状态漏计）；已重新 `cargo check`（默认特性）+ guardrails 14/14 + 重构建验证。
- **环境:** rustup 1.29.3 + Rust 1.99.1（USTC 镜像）+ MSVC Build Tools 2022；`cargo fetch --locked`。
- **实现:**
  - `new_navigation.rs`：`ShowWindow`（day/week/month）、`project_show` 映射、`projectShow` JSON 往返、`project_show_key`；
  - `project_head.rs`：Recent 项目分组右键「Sessions to show ▸ All / Last 24 hours / Last 7 days / Last 30 days」；
  - `view_model/older.rs`：按项目时间窗过滤（保护选中/置顶/运行中/有运行子会话/审批/提问/未读/失败/手动隐藏/归档），并按项目计数；
  - `view_model.rs`：项目分组保留（即便 0 可见）、`Row::Older` 摘要行、`base_count` 计入被过滤根会话避免空态；
  - `row.rs`：摘要行按 singular/plural i18n 渲染并可点击展开/收起（`NavState.show_older`，内存态）；
  - `memory.rs`：从 `mod.rs` 拆出 perf-monitor 字节统计（满足 800 行硬上限）；
  - `stories/scenes.rs`：`sidebar-project-window` / `sidebar-project-window-open` 场景。
- **发现并修复:**
  - 空项目分组（全被时间窗过滤）因 `entries.is_empty()` 被丢弃 → `empty` 同时看 `older.is_some()`；
  - 项目菜单 item id 需用裸 `projectShow:*`（而非 `navv:` 前缀），否则不会进入 `project_head` 的 picked 分支；
  - 文件行数超 800 触发 arch-check → 拆出 `older.rs`、`memory.rs`。
- **验证:** `cargo check -p opencode-desktop`（no-default knobs 与默认特性）通过；`cargo build -p opencode-desktop --no-default-features --features knobs`；guardrails 14/14 通过；fixture 截图+tap 脚本验证：菜单显示当前值、切换 Last 7 days 后 lumen 摘要消失并出现旧会话、摘要行点击展开 kiln 9 条、折叠分组计数徽标=4、深浅主题正常。
- **隔离:** 未触碰用户运行中的 stable 实例/数据；验证全部用 `--fixture` headless 截图。
- **待办:** 等待 #77110 maintainer design approval 后再提 PR（分支已含完整 commit，可直接开 PR）。
