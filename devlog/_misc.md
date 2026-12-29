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
