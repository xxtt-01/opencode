# 设计：侧边栏按项目时间过滤（Sessions to show）与底部折叠区展开滚动

> 状态：已提交上游 issue——bug #77109（展开 Hidden 不滚动）、feature #77110（项目级 Sessions to show 时间窗），2026-12-29；尚未提交 PR，feature 等待 maintainer design approval。
> 本地实现：#77110 已在分支 `project-time-filter`（基于 `upstream/dev` 23e470478f）完成并验证，见 fork 分支提交 `5e8f2ced63`；未包含本 fork `dev` 上的 devlog/设计文档提交。
> 范围：OpenCode (Rune) Desktop / Web 的侧边栏 Recent 列表。

## 1. 背景

- 「全部隐藏 ▸ 1 周」的真实语义是把项目当前所有会话**从现在起隐藏 1 周**，不是按会话年龄筛选。
- 隐藏是会话级偏好，被隐藏会话进入侧边栏底部默认折叠的「已隐藏」分组；项目分组只从可见会话聚合，全隐藏后项目分组头（含 `+` 新建会话、右键菜单）整体消失。
- 旧版全局「Sessions to show / 显示的会话」时间窗（All / 最近 24 小时 / 7 天 / 30 天）已在 #71934 被移除，但 `navigation.setting.show.*` 翻译键仍保留在所有语言中。
- 底部「已隐藏」展开后新行出现在视口下方，列表不会自动滚动，用户看不到展开结果。

## 2. 目标

1. 为 Recent 侧边栏提供**按项目、持久化、opt-in** 的会话时间窗：只显示最近 X 内活跃的会话，其余从该项目的分组中过滤掉。
2. 无论过滤掉多少会话，**项目分组永不消失**：保留标题、`+` 新建会话、右键菜单，并显示可点击的「已隐藏 N 个更早的会话」摘要行。
3. 展开底部折叠分组时，把新展开的内容滚入视口。

## 3. 非目标

- 不恢复旧的全局「Sessions to show」控件，不改 List options 菜单结构。
- 不改变「全部隐藏 ▸ …」、单会话 Hide、Hidden 分组、Close、Auto-archive 的现有语义。
- 不恢复侧边栏滚动条（#75161 已明确不做）。
- 不增加自定义天数输入；不提供全局默认值。
- Manual（打开的标签页）排序不受影响；Home / Search 不受影响。

## 4. 用户可见行为

### 4.1 入口与选项

- 位置：Recent 排序 + 按项目分组时，项目分组标题右键菜单新增一项 **显示的会话 ▸**（`navigation.setting.show.title`），位置在「全部隐藏 ▸」之后、分隔线/编辑项目之前。
- 选项（单选，当前值带 radio，菜单项右侧显示当前值）：
  - 全部（`navigation.setting.show.all`）— 默认
  - 最近 24 小时（`navigation.setting.show.day`）
  - 最近 7 天（`navigation.setting.show.week`）
  - 最近 30 天（`navigation.setting.show.month`）
- Manual 排序的项目分组菜单（Close all）不显示该项。
- 存续：按 `(server, project_id)` 保存到 `settings.v3.navigation.projectShow`；重启、切窗口后保持。选「全部」时从映射中删除该键。

### 4.2 过滤规则

- 作用域：Sort = Recent 的所有分组方式都生效（规则属于项目，不随分组方式消失）；Manual 不生效。
- 年龄基准：该会话的 Recent 活动时间（与 Recent 排序使用同一时间戳 `NavSession.activity` / `recent_page.time`），不是创建时间。
- 被过滤条件：`now - activity > 阈值` 的根会话，且不在保护名单。
- **保护名单（永远显示）**：
  - 当前选中/打开的会话（本轮/当前路由）
  - 置顶会话（Pinned 区照常显示）
  - 运行中（Working）或存在运行中子会话（`running_children > 0`）
  - 需要你处理：等待审批/提问（requests），或状态为 Unread / Failed
  - 已被手动隐藏（Hide / Hide until reply）的会话仍按原规则进入「已隐藏」分组，不受时间窗影响
- 子会话（subagent）跟随父会话的可见性；需要关注的子会话按现有 `must_show` 规则照常浮现。
- 被过滤会话不写入 `session.preferences`，不进入「已隐藏」分组，不改变任何会话状态；把项目窗口改回「全部」或等待过滤器关闭后立即恢复显示。
- 已打开的旧会话（选中）仍显示；发送新消息后 `activity` 更新，自然回到时间窗内。

### 4.3 分组保留与摘要行

- 只要项目下存在会话（含被时间窗过滤掉的），就为其生成项目分组，即使窗口内 0 条可见。
- 被时间窗过滤的会话数量记为 `older_count`；> 0 时在该项目分组内显示一行弱化摘要行：
  - 文案：`rune.navigation.section.olderHidden`（`{{count}} older sessions hidden` / `已隐藏 {{count}} 个更早的会话`），带展开 chevron，可聚焦、可点击（`role=button`，带 `expanded` 状态）。
  - 默认折叠；点击后在该项目分组内临时展开旧的会话行（正常行样式、按活动时间排序），再点收起。
  - 展开状态存 `NavState.show_older: Shared<HashSet<String>>`（窗口内、本次运行有效，不持久化），键为项目 section id（`project:{server}\0{project_id}`）。
  - 摘要行始终保留在组内，展开时旧会话显示在摘要行上方或下方由实现阶段按视觉效果定（推荐：摘要行在旧会话之上，点击展开/收起）。
- 可见会话仍按现有规则排序；摘要行排在项目分组可见会话之后。
- 项目分组若只有摘要行（0 条可见会话），分组头照常显示（含计数、`+` 新建会话、右键菜单），折叠时计数至少为 1（摘要行）。`+` 新建的会话进入该分组后正常显示。
- **空列表判定**：`base_count` 必须把「被时间窗过滤但计入摘要行的根会话」算进去，`empty` 不能因此变成 `true`——否则当所有项目的会话都被时间过滤时，界面会落入「No sessions yet」空态并吞掉所有分组与摘要行。
- `older_count` 只统计「本应作为 Active 行、但被时间窗过滤」的根会话；已手动隐藏（Hidden 分组）、已归档、已关闭项目、被过滤项目的子会话不重复计入。
- 说明：手动「全部隐藏」把项目所有会话移入「已隐藏」时，分组是否保留不在本次改动内（保持现状）。

### 4.4 底部折叠区展开滚动（Bug 修复）

- 任意可折叠分区标题点击/键盘激活展开时，若新展开的内容会落在视口之外，列表自动滚动使内容可见：
  - 内容较短（整个分区可放进视口）：滚到能完整看到摘要/前几行+末尾行；
  - 内容超出视口：把分区标题和最先出现的行滚入视口顶部；
  - Hidden 分区是典型场景。
- 仅展开时触发；折叠不滚动；不改变滚动条策略。
- 实现位置：`shell/navigation/list/section.rs` 的折叠头 `on_press`；滚动目标通过 `SCROLL_KEY` 的 `scroll_into_view_in` / `scroll_to_y` 完成，必要时在状态切换后的下一帧执行。

## 5. 数据与状态模型

### 5.1 持久化（`packages/desktop/features/settings/src/new_navigation.rs`）

```jsonc
// settings.v3.navigation
"projectShow": {
  "<server>\0<project_id>": "day" | "week" | "month"
}
```

- Rust：`NavigationSettings.project_show: BTreeMap<String, ShowWindow>`（`ShowWindow` 为 `Day|Week|Month`，缺席即 All；`from_json` 忽略非法值，`to_json` 仅写非空映射）。
- 通过 `s.change_settings(|s| ...)` 修改，沿用现有持久化与跨窗口同步机制。

### 5.2 内存状态

- `NavState.show_older: model::Shared<HashSet<String>>`：本次运行展开摘要行的项目（不持久化）。
- `ViewInput` 增加 `show_older`（来自 NavState），`source.rs` 填充；`project()` 直接从传入的 `settings.project_show` 读规则，无需改 `ViewInput`。
- `cached_view` 的 stamp 已覆盖 `settings` 与 `NEW_NAV` slot，`show_older` 通过 `state_mut(s)` 变更即可触发重算。

### 5.3 投影（`shell/navigation/view_model.rs`）

- 计算每个可达根会话是否被时间窗过滤 `age_hidden[idx]`（保护名单见 4.2）；子会话继承父状态。
- `Zone` 分配：`age_hidden` 的根不进入 `placed`（Active）也不进入 `hidden_list`（Hidden）；若所属项目在 `show_older` 中则跳过过滤（按普通会话处理），但 `older_count` 仍按规则计算（与展开状态无关）。
- 项目分桶（`GroupBy::Project`）：现有 `buckets` 仅由 `body_sessions`/shelf 生成；改为同时纳入存在被过滤根会话的项目，并记录 `older_count` 与 `older_roots`（按项目）。展开时 `older_roots` 重新纳入 `body_sessions` 正常排序，摘要行仍保留并显示展开态。
- 占位行：新增 `Row::Older(OlderRow { project_key, count, expanded })`；在 `sections::finish` 后/构造 `Spec` 时把该行追加到对应项目 `SpecEntries::Sessions` 的末尾（展开时把旧会话行插入摘要行之前）。
- `base_count` 包含被时间窗过滤的根会话（避免 `empty` 误判为空）；`folded_count`、行高、focus stops、`order`、`hidden_sessions` 等需把占位行算作一行（不进入 `hidden_sessions`）。
- 时间推进：`read_cache_stamp` 的 `now_min` 已按分钟进入缓存戳，阈值到期/会话变旧会在下一分钟重新投影，无需额外定时器。
- 缓存快路径：`try_patch_selection` / `try_patch_drafts` 对含 `Row::Older` 的分区保持正确（必要时保守返回 `None` 回退全量投影）；`show_older` 的变更通过 `state_mut(s)` 触发 `NEW_NAV` slot 版本变化（现有 `new_nav: slot(s, &NEW_NAV)` 覆盖）。
- 摘要行点击：切换 `show_older` 中项目 id，触发重新投影；不改 settings。

### 5.4 菜单与交互（`shell/view/sidebar/project_head.rs`）

- `open_menu`：Recent（`Clear::Hide`）且有 `project` 时加入子菜单：
  - `submenu_value("navv:projectShow", t!("navigation.setting.show.title"), current_label, submenu)`；
  - 子项 id：`navv:projectShow:all|day|week|month`，`radio` 当前值。
  - 选中后 map：`all` 删除键；其它写入 `ShowWindow`。
- 需把 `project_show` 当前值传给 `Group`（或用 `s.settings` 直接读取），与 `project.id`、`g.server` 组键。

### 5.5 渲染（`row.rs` / `list.rs` / `sections.rs`）

- 摘要行：弱化文本 + chevron 图标，参考 subagent 的 “Show more” 行/现有可折叠行交互；高度与普通紧凑行一致（28 pt），适配浅/深色、RTL（`focus-states`/`rtl-aware-development` 规则）。
- `row_height`、`NavLine`、`keep_row`、`row_matches_deferred`、`group_drag` spans 等同步支持新 Row 变体。
- 行元素 key：如 `nav-older-{section_id}`；`focus_stops` 把摘要行当作可聚焦项（`is_row = true` 或单独标志），键盘展开/收起走 `on_press`。

### 5.6 新增/复用文案

- 复用（已存在于 official/fill，全语言可用）：`navigation.setting.show.title/.all/.day/.week/.month`、`ui.common.showLess`（如需）。
- 新增（`locales/rune/en.json`，中文补 `locales/rune/zh.json`）：
  - `rune.navigation.section.olderHidden.one` = `1 older session hidden`
  - `rune.navigation.section.olderHidden.other` = `{{count}} older sessions hidden`
  - 中文：`已隐藏 {{count}} 个更早的会话`
- 其他语言缺省回退英文（`opencode-i18n` 机制，guardrail 仅校验 key 不校验覆盖率）。

## 6. 落点清单

| 文件 | 改动 |
|---|---|
| `packages/desktop/features/settings/src/new_navigation.rs` | `ShowWindow`、`project_show` 字段、JSON 往返 |
| `packages/desktop/apps/desktop/src/shell/view/sidebar/project_head.rs` | 项目菜单新增「显示的会话 ▸」及选中处理 |
| `packages/desktop/apps/desktop/src/shell/navigation/model.rs` | `OlderRow` / `Row::Older`、`ViewInput` 字段 |
| `packages/desktop/apps/desktop/src/shell/navigation/source.rs` | 传入 `show_older`（`ViewInput`） |
| `packages/desktop/apps/desktop/src/shell/navigation/mod.rs` | `NavState.show_older`、缓存失效、内存统计 |
| `packages/desktop/apps/desktop/src/shell/navigation/view_model.rs` | 过滤、保护名单、分桶保留、占位行、排序/展开 |
| `packages/desktop/apps/desktop/src/shell/navigation/row.rs` | 渲染摘要行 |
| `packages/desktop/apps/desktop/src/shell/navigation/list.rs`、`list/section.rs` | 行高/focus/点击、展开滚动修复 |
| `packages/desktop/crates/opencode-i18n/locales/rune/{en,zh}.json` | 新文案 |
| `packages/desktop/apps/desktop/src/stories/...` | fixture/story 场景（如 sidebar-hidden / 新场景），用于截图验证 |

不涉及 `struct App` 新增字段（`NavState` 在 `StateSlots` 内），不新增自动化测试（desktop 策略禁止），不触碰 `packages/desktop` 之外的包。

## 7. 验证计划

- 环境：安装 Rust 1.99.1（`packages/desktop/rust-toolchain.toml`）+ MSVC 生成工具；使用隔离的 dev 配置运行，不触碰用户正在运行的 stable 实例及数据。
- 构建：`cd packages/desktop && cargo check -p opencode-desktop`，`pwsh scripts/dev-fast.ps1` 运行 fixture/story。
- 手动/截图验证：
  - 时间过滤：All / 24h / 7d / 30d 切换、运行中/未读/置顶/选中旧会话仍显示、项目仅剩摘要行时仍可 `+` 新建会话、摘要行展开/收起、重启持久化、跨窗口同步；
  - 展开滚动：Hidden 分组短列表与长列表展开均可见内容；其他底部折叠组合同样生效；折叠不滚动；
  - 浅/深色、窄窗口、RTL 基本检查。
- 提交前：`cd packages/desktop && pwsh scripts/guardrails.ps1`；按 `pull-request` skill 的 PR 规范与 `bun run lint:changed`。

## 8. 分阶段交付

1. **Bug 修复 PR**（独立、小）：`fix(desktop): scroll expanded sidebar section into view`，`Fixes #<bug issue>`。
2. **Feature PR**（等 maintainer design approval 后）：按本文档实现，`feat(desktop): ...`，引用 feature issue（feat 免 issue 但引用更好），附前后截图。
3. 若维护者倾向与 #75413 的计数型 “Sessions to show” 合并，则调整本节（保留时间窗逻辑，样式/菜单对齐）。
