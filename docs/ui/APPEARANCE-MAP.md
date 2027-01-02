# OpenCode (Rune) 桌面应用外观地图

面向后续「布局 / 主题 / 样式」二次修改的中文导航。图数据由 graphify 生成在本地 `graphify-out/`（不入 git），扫描范围由仓库根 `.graphifyignore` 固化。术语见 [GLOSSARY.md](../../GLOSSARY.md)。

| 项 | 值 |
| --- | --- |
| 目标界面 | 桌面应用 **OpenCode (Rune)**（`packages/desktop`） |
| 扫描范围 | 2,590 个文件（代码 2,571 + 文档 19），约 367 万词 |
| 图规模 | 96,184 节点 · 267,432 边 · 1,294 社区 |
| 抽取构成 | 96% EXTRACTED · 4% INFERRED（11,516 条，平均置信度 0.78） |
| 建图日期 | 2027-01-02 |

---

## 0. 怎么查这张地图

### 0.1 按主题查（直接读本文件）

- 第 1 节 **主题配色**：47 套主题的源文件、生成链、运行时解析、自定义/插件主题、设置页主题选择器。
- 第 2 节 **布局结构**：窗口框架、侧边栏、标签页/分栏/面板、会话视图、浮层与对话框、设置页。
- 第 3 节 **组件样式与动效**：设计系统基础、字体排版、图标与声音、动效、Psychoscript 插件 UI、离屏验证。
- 第 4 节 **外观修改工作流**：查地图 → 改动 → 验证 → 更新地图 → 提交的约定。

### 0.2 用命令行精确查（在仓库根运行）

```powershell
# 精确到「文件:符号」，返回 file:line 与定义行（最可靠）
graphify def "packages/desktop/crates/opencode-ui/src/palette.rs:pal"

# 谁调用 / 它调用谁（同名符号用 文件:符号 消歧）
graphify callers "packages/desktop/crates/opencode-ui/src/palette.rs:pal"
graphify callees "packages/desktop/crates/opencode-ui/src/palette.rs:pal"

# 谁导入了某个文件
graphify importers packages/desktop/crates/opencode-ui/src/themes.rs

# 广度搜索（BFS）：问题越具体返回越少；--budget 控制输出量，--depth 控制深度
graphify query "sidebar width resize handle" --budget 800 --depth 2

# 其它：最短路径 / 解释节点 / 社区报告
graphify path "App" "Pal"
graphify explain "Pal"
```

实测注意：

- `graphify outline <文件>` 遇到同名文件（如多个 `sidebar.rs`）可能解析到另一个同名文件；要精确请用 `graphify def "完整路径:符号"`，或直接 `Grep`/`Read`。
- 本机未安装 ripgrep，`graphify callers` 会提示跳过 rg 交叉校验；结果仍可用，必要时用 Grep 复核。
- `graphify query` 的起手节点是关键词匹配，宽泛问题会命中数百节点被预算截断；优先用具体符号名 + `def`/`callers`。
- 地图不是全部：未纳入范围的文件（见 0.4）请直接读源码。

### 0.3 图形浏览

- 浏览器打开 `graphify-out/graph.html`：超过 5,000 节点时自动聚合为社区视图（1,294 个社区节点、16,049 条跨社区边），可搜索、点开看社区内部节点。
- `graphify-out/GRAPH_REPORT.md`：God Nodes、社区导航、意外连接、建议问题（约 367 KB）。
- **God Nodes（最连接的枢纽）**：`App`（7,185 边）、`ServerKey`（2,410）、`Pal`（2,280）、`SettingsHost`（748）、`Transcript`（666）、`Server`（504）、`SessionInfo`（467）、`WireError`（464）、`BrowserSurfaceHost`（443）。
- **与外观最相关的命名社区**：`desktop shell · window frame`、`opencode-ui · palette & tokens`、`opencode-ui · theme catalog`、`opencode-ui · theme swatches`、`desktop appearance · custom themes`、`settings · theme picker`、`session-view · markdown style`、`panels · pane dispatch`、`desktop stories · story fixtures`、`ui theme · v1 resolver` / `ui theme · v2 resolver`、`theme tools · themes.ts generator`。

### 0.4 范围与更新

**纳入（`.graphifyignore`）**

- `packages/desktop/crates/{opencode-ui, session-view, opencode-kit, opencode-pickers, opencode-code-view, terminal, browser-pane}`
- `packages/desktop/apps/desktop/{src, tools, assets/theme.json, assets/themes.json}`
- `packages/desktop/features/`（全部功能，含 `settings`、`panels`、`switcher` 等）
- `packages/desktop/plugins/rune-ui/`
- `packages/desktop` 根目录说明文档与 `docs/`（不含 `THIRD_PARTY_NOTICES.md`、`docs/assets/`）
- `packages/ui/src/theme/`（47 套主题源 + resolver）与 `packages/ui/src/styles/`（token CSS），以及 `packages/ui/AGENTS.md`
- 仓库根 `AGENTS.md`

**未纳入（需要时再扩展）**：`crates/opencode-plugin-runtime`（插件/自定义主题的 Rust 解析器 `theme.rs`）、`crates/opencode-i18n`、`crates/opencode-kernel`、`crates/opencode-runtime`、其他 `apps/*`（`web`、`installer`、`browser-engine`、`office-engine`）、其他 `plugins/*`、`vendor/`、`scripts/`、`perf/`、图片与音频资产。外部图标 crate `rune-theme-opencode` 不在本仓库内。

**增量更新**

- 纯代码改动（Rust / TS / JSON）后，在仓库根运行 `graphify update .`：纯 AST、无需 LLM（实测无改动时输出 `Incremental: none of the 2590 scanned files differ from the last build`）。
- 文档（`.md`）改动后，`graphify update .` 只覆盖代码；文档语义需在 AI 会话里执行 `/graphify --update`。
- 修改 `.graphifyignore` 增删范围后需要重新完整建图（可让助手执行）。

---

## 1. 主题配色（Theme & Palette）

### 1.1 数据流

```
packages/ui/src/theme/themes/*.json            47 套主题源（v1 palette + overrides；部分含 v2Overrides）
        │  bun packages/desktop/apps/desktop/tools/themes.ts packages/ui/src/theme
        │  （白名单 V1/V2 token，逐套跑 v1+v2 resolver 后合并；oc-2 只输出 v1）
        ▼
packages/desktop/apps/desktop/assets/themes.json      47 套解析结果（运行时主题目录）

packages/ui/src/styles/tokens/colors.css      v2 原始调色变量
packages/ui/src/styles/tokens/theme.css       v2 语义变量（light :root / :266，dark data-color-scheme / :395）
        │  python packages/desktop/apps/desktop/tools/theme.py
        ▼
packages/desktop/apps/desktop/assets/theme.json       默认主题 oc-2 的 v2 基底（palette + blend + numbers）

        │  crates/opencode-ui/build.rs → default_oc2.rs / themes.min.json（macOS bundle）
        │  crates/opencode-ui/build_themes.rs → packed 元数据表 + 冷池 DEFLATE
        ▼
crates/opencode-ui/src/themes.rs    主题目录与选择状态（来源优先级 Bundled < Host < Custom < Plugin）
crates/opencode-ui/src/themes/{bundle,packed,web}.rs   各平台读取实现
        │
        ▼
crates/opencode-ui/src/palette.rs   Pal / V2 / build() / token() / pal(dark) / kit()
        │
        ▼
视图：apps/desktop/src/shell/view/palette_sync.rs 每窗同步主题、系统对比度、可读性后取 pal

自定义主题：apps/desktop/src/shell/appearance/custom_themes.rs
            ~/.config/opencode/themes/*.json（或 $OPENCODE_CONFIG_DIR/themes）与 <项目>/.opencode/themes/*.json，同 id 项目覆盖用户
插件主题：  apps/desktop/src/plugin_host/bridge/contrib.rs（插件id:主题id）→ sync_plugin_themes
设置页：    features/settings/src/pages/theme_picker.rs + machine.rs（选择弹层）、theme_swatch.rs（色卡）
```

### 1.2 关键文件表

| 文件 | 职责 | 关键位置 |
| --- | --- | --- |
| `packages/ui/src/theme/themes/*.json` | 47 套内置主题源：`{$schema,name,id,light,dark}`，每个 variant 为 `palette + overrides`，少数带 `v2Overrides` | `packages/ui/src/theme/types.ts:34-42` |
| `packages/ui/src/theme/resolve.ts` | v1 解析：palette/seeds → 色阶 → overrides | `:4` |
| `packages/ui/src/theme/v2/resolve.ts` | v2 解析：primitives → 合并 semantics/dynamic/foreground/v1 bridge/v2Overrides | `:278`、`:390-398`；依赖 `v2/mapping.ts`、`foreground.ts`、`default-primitives.ts` |
| `packages/ui/src/theme/index.ts`、`context.tsx` | 统一导出 v1/v2 resolve 与 themeToCss；把两套 CSS 注入 `:root` | `index.ts:20-29`、`context.tsx:200-204` |
| `packages/ui/src/styles/tokens/colors.css`、`tokens/theme.css`、`styles/theme.css` | v2 原始色、v2 语义变量、v1/OC-2 回退变量与字体阴影 | `tokens/theme.css:266,395`、`styles/theme.css:87,361` |
| `packages/desktop/apps/desktop/tools/themes.ts` | 生成 `assets/themes.json`；V2 白名单 `:19-88`、V1 白名单 `:89-115`、合并 `:158-163`、oc-2 只输出 V1 `:165`、显示名 `:146-148`、oc-2 置首 `:150-153` | 运行：`bun tools/themes.ts packages/ui/src/theme > assets/themes.json` |
| `packages/desktop/apps/desktop/tools/theme.py` | 生成 `assets/theme.json`（默认 oc-2 的 v2 基底，只保留纯色 token） | `:12-71` |
| `packages/desktop/assets/theme.json`、`assets/themes.json` | 默认主题 v2 基底；47 套主题目录（运行时读取的资产） | — |
| `packages/desktop/crates/opencode-ui/build.rs` | 合成 `default_oc2.rs`；macOS bundle 生成 `themes_index.rs` / `themes.min.json`；wasm 压缩 JSON；原生调用 `write_packed` | `:603-638`、`:499-570`、`:614-636` |
| `packages/desktop/crates/opencode-ui/build_themes.rs` | bundle 索引 `render_themes_index`；`pack_themes` 打包非默认主题；`render_packed_rs` / `write_packed` | `:88-105`、`:200`、`:386-409`、`:416-429` |
| `packages/desktop/crates/opencode-ui/src/themes.rs` | 主题目录与选择状态；`ThemeSource` 优先级；`overlay_tokens` 叠加；`register` / `sync_custom_themes` / `sync_plugin_themes`；`value_for_mode`；强制对比主题 `rune-system-contrast` | `:40-45`、`:220-227`、`:238`、`:295-312`、`:500-537`、`:551` |
| `packages/desktop/crates/opencode-ui/src/themes/bundle.rs` | macOS bundle：读 `themes.min.json` 并校验长度/FNV | `:1-11` |
| `packages/desktop/crates/opencode-ui/src/themes/packed.rs` | 原生 packed 表：元数据零解压，冷池首次取 token 时解压 | `:1-8` |
| `packages/desktop/crates/opencode-ui/src/themes/web.rs` | wasm：首帧用默认 oc-2，异步拉全量主题；手工维护 `BUNDLED_HEADERS` | `:1-10`、`:23-36` |
| `packages/desktop/crates/opencode-ui/src/palette.rs` | `Pal` 颜色表、`V2` 语义色、`build()`、`token()`、`pal(dark)` 缓存、`kit()`；`default_oc2` 基底；`Theme::from_json` 合并 | `:13-127`、`:146`、`:301-302`、`:393-411`、`:416-444`、`:484`、`:595`、`:720-740` |
| `packages/desktop/crates/opencode-ui/src/theme_swatch.rs` | 47 套内置主题预计算明暗色带（硬编码清单，`:147` 编译期校验） | `:47-130`、`:175` |
| `packages/desktop/apps/desktop/src/shell/appearance/custom_themes.rs` | 自定义主题：目录发现、扫描/热重载状态机、id 校验、解析并 `sync_custom_themes` | `:1-3`、`:322-358`、`:388-389`、`:415-427`、`:478` |
| `packages/desktop/apps/desktop/src/shell/view/palette_sync.rs` | 每窗取 `pal` 的接线点（主题/对比度/可读性变化时刷新） | `:45-99` |
| `packages/desktop/features/settings/src/pages/theme_picker.rs` + `machine.rs` | Settings › Appearance 主题选择弹层（5 段色卡、搜索、悬停/键盘实时预览；Preview 预热 180ms / 回落 35ms） | `theme_picker.rs:1-2,262`、`machine.rs:1-11,46-61` |
| `packages/desktop/apps/desktop/src/dialogs/settings/theme_split.rs` | 仅 wasm 拆分构建的 `theme_catalog` 懒加载边界 | `:1-11` |
| `packages/desktop/apps/desktop/src/plugin_host/bridge/contrib.rs` | 插件主题贡献入口（`插件id:主题id` → `sync_plugin_themes`） | `:171-181` |

### 1.3 修改场景 → 文件

| 想改什么 | 改哪里 | 之后要做什么 |
| --- | --- | --- |
| 默认主题 `oc-2` 配色（v2 基底） | `packages/ui/src/styles/tokens/colors.css`、`tokens/theme.css` | 重跑 `tools/theme.py` 生成 `assets/theme.json`；同步色卡 `packages/ui/src/theme/swatch.ts:16` 与 `crates/opencode-ui/src/theme_swatch.rs` |
| 默认主题 `oc-2` 的代码配色（v1） | `packages/ui/src/theme/themes/oc-2.json` | 重跑 `tools/themes.ts` 得 `assets/themes.json`（注意 oc-2 的 v2Overrides 不进桌面，`themes.ts:165`） |
| 某套内置主题 | `packages/ui/src/theme/themes/<id>.json` | 重跑 `tools/themes.ts` 重写 `assets/themes.json`（bundle / packed / wasm 都从它派生） |
| 新增一套内置主题 | 新增 `themes/<新id>.json`，在 `packages/ui/src/theme/context.tsx:79` 附近补显示名 | 重跑 `tools/themes.ts`；再补三处手工清单：`crates/opencode-ui/src/theme_swatch.rs:47-130`、`crates/opencode-ui/src/themes/web.rs:23-36` 的 `BUNDLED_HEADERS`、`packages/ui/src/theme/swatch.ts:143` |
| 新增/调整 token（v2） | `packages/ui/src/styles/tokens/theme.css` 与 `packages/ui/src/theme/v2/mapping.ts`；桌面白名单 `tools/themes.ts:19-88`；`crates/opencode-ui/src/palette.rs` 的 `Pal`/`V2` 字段、`build()`、`token()`；插件侧 `crates/opencode-plugin-runtime/src/theme/tokens.rs` 与 `theme.rs:29`（该 crate 不在图内） | 重新生成主题资产 + 编译 |
| 新增/调整 token（v1） | `packages/ui/src/theme/resolve.ts`、`tools/themes.ts:89-115`、`palette.rs` v1 部分 | 重新生成 + 编译 |
| 自定义主题机制 | `apps/desktop/src/shell/appearance/custom_themes.rs`、`themes.rs`（合并与优先级）、Rust resolver `crates/opencode-plugin-runtime/src/theme.rs` 与 `theme/{resolve,tokens,v1,color}.rs`；文件格式 schema `packages/ui/src/theme/desktop-theme.schema.json` | — |
| 设置页主题选择器 | `features/settings/src/pages/theme_picker.rs`、`theme_picker/machine.rs`、`theme_swatch.rs` | 看 `stories/shell/appearance.rs` |

### 1.4 地图内对应节点（查法示例）

```powershell
graphify def "packages/desktop/crates/opencode-ui/src/themes.rs:ThemeSource"
graphify def "packages/desktop/crates/opencode-ui/src/palette.rs:pal"
graphify callers "packages/desktop/crates/opencode-ui/src/palette.rs:pal"
graphify query "theme picker preview machine" --budget 600
```

相关社区：`opencode-ui · theme catalog`（C526）、`opencode-ui · palette & tokens`（C469）、`opencode-ui · bundled themes`（C1060）、`opencode-ui · wasm theme loader`（C533）、`opencode-ui · theme swatches`（C1100）、`desktop appearance · custom themes`（C453）、`theme tools · themes.ts generator`（C1171）、`ui theme · v1 resolver`（C1123）/ `v2 resolver`（C1054）/ `ui theme · provider & swatches`（C820）、`settings · theme picker`（C890）。

---

## 2. 布局结构（Layout）

### 2.1 窗口框架

```
apps/desktop/src/shell/view/mod.rs
  app()  (:122)  窗口根：zoom、窄屏(<768pt)、safe area
    ├─ 按状态选页面：stories / 独立设置窗 settings_window::shell (:244) / 连接页 / 主 shell() (:252)
    └─ 叠加：overlay_dispatcher.render_all → portal::host_layers() → splash (:256-259)
       最外层：glitch::wrap (:380, Rewind) 与 knobs::layer (:383, 调试层，zoom 之外)

  shell() (:422)
    row.key("window")
      ├─ sidebar::peek → sidebar_region (:628)      左侧边栏 240（136–640），可拖拽 resize_handle (:672)
      ├─ main_content (:629)                         main-content → panel-frame/surface → panel → panel-body（圆角 10、margin 8）
      ├─ side_toggle (:633) → panels::view::side_region (:644)   右侧 Panel 列（features/panels）
      ├─ bottom-dock-wrap (:649-663)                底部停靠区
      ├─ panels::view::resize_handle (:674)         面板分隔拖拽
      └─ sidebar_toggle (:679)
    window-body (:685) = window-main + window.right
    window-column (:736) += window.bottom、触控栏、底部留白
```

- 浮层层序（底→顶，`apps/desktop/src/shell/overlays.rs:35-73`）：`SURFACE_POPOVER → SWITCHER → MEDIA_LIGHTBOX → ACTION_DIALOG → FLOATING_CHROME → DIALOG → ELEVATED_DIALOG → CHROME_POPUP → PLUGIN_TOP → TOAST`；键带 `overlays.rs:14`、Escape 带 `:78`；注册在 `apps/desktop/src/kernel.rs:292-336`。
- 无独立原生状态栏；仅 `crate::diag.debug` 时加 `composer::status_bar`（`shell/view/session.rs:413-421`）；toast 在右下角（`opencode-ui/src/toast/mod.rs:1`）。

#### 平面外壳（Flat shell，仅 Windows 宽屏侧边标签）
- 判定集中在 `WindowChrome.flat`（`shell/view/chrome.rs`：Windows + `TabLayout::Vertical` + 非窄窗 + 非底部标题栏），`set_chrome` 同步写入 `opencode_ui::style::set_flat`，其它布局/平台/窄窗/顶部标签一律保持上游外观。
- 三列到顶：`Sidebar`、主内容区、右侧 `Panel` 列都从窗口顶边开始，各有 36pt **列顶行**（`shell/view/flat.rs::sidebar_top_row` / `main_top_row`；右列为 `features/panels` 的 36pt 标签条）。左列顶行下方不画横线（`Sidebar` 动作区与会话列表之间也无横线）；主区顶行底部 1px 横线与右列顶行/标签条底部 1px 横线保留。列间 1px 竖线（`flat-sidebar-rule`、`side-rule-left`）从顶边贯通到底。侧栏折叠后左列归零，应用菜单与侧栏开关并入主区顶行左侧。
- 原生窗口按钮（caption）预留：`set_chrome` 在 flat 下把 `caption_w` 取上报值与此处保守下限 `3 × 46pt / zoom` 的较大者（LTR、非全屏），主区顶行（右列关闭时）与右列顶行都用它避让 min/max/close；`PanelChrome.caption_w` ⇒ `tab_bar` 的 `caption_pad`，Full panel 按钮距窗口按钮区 12pt。
- 主区顶行右侧在会话页只放「摘要」（details）与「审查」（review toggle）两个按钮；用量环 + token 数 + 费用（原生 `context` 控件）在 flat 会话页移入 composer 工具行右端、麦克风/发送左侧（`header/plugins.rs::{context_in_composer,composer_context_usage,composer_context_stamp}`；`shell/view/composer/toolbar.rs` 的 `ContextSlot` 按工具行宽度选完整/仅圆环/隐藏，并计入 `folds` 折行预算）。非 flat、非会话页与草稿页保持原逻辑。
- 主区去 8pt 留白与 10pt 圆角（`shell/view/mod.rs::shell` 的 `surface` flat 分支）；右列去 4pt bleed/浮卡/圆角（`features/panels/src/view/region/frame.rs` 的 `side_bleed()/card_radius()`）；底部停靠区贴边并加 1px 顶线（`features/panels/src/dock.rs`）。审查切换从窗口最右回归主区顶行（`shell/view/flat.rs::main_top_row` 内联 `side-toggle`，`focus_mode::wrap_side_toggle` flat 分支不再 pin；`pinned_review_toggle` flat 恒真）。
- 圆角分级：结构性容器（分栏、主区、左右面板、内嵌设置等）0pt 由 `opencode_ui::style::container_radius` 提供；按钮/输入框/标签/卡片以及弹出菜单、浮出面板（popover/tooltip）、对话框、Toast 6pt 由 `control_radius` 提供；徽章与小指示器 4pt 由 `badge_radius` 提供（`opencode-ui/src/style.rs`）。阴影由 `Elevate` 在 flat 下 no-op、浮层改用 `SurfaceEdge::surface_edge`（纯色底 + 1px 边框）；聚焦模式在 flat 下 `resolve_hud` 取 `Solid`，无毛玻璃。
- 内嵌设置与独立设置窗：设置页改为左导航轨 + 1px 竖线 + 独立滚动内容列（`features/settings/src/shell.rs::view_inner`）；独立设置窗贴边、无圆角/阴影、标题栏下 1px 线（`shell/view/settings_window.rs`）。

### 2.2 关键文件表

| 区域 | 文件 | 职责与关键位置 |
| --- | --- | --- |
| 壳层/框架 | `apps/desktop/src/shell/view/mod.rs` | `app()` `:122`（窄屏 `:158-174`、设置窗 `:244`、主 shell `:252`、根节点 `:267`）；`shell()` `:422`（flat 分支：跳过通栏 titlebar/inset、`surface` 贴边、`flat::main_top_row`；`main_content` `:629`、`window-body` `:685`、`window-column` `:736`） |
| | `shell/view/flat.rs`、`shell/view/chrome.rs` | 平面外壳判定 `WindowChrome.flat`（`chrome.rs:65,150`）及 caption 保留宽度下限；三列顶行 `sidebar_top_row` / `main_top_row`（`flat.rs`）；`opencode_ui::style::{flat,container_radius,control_radius,badge_radius}` |
| | `shell/view/chrome.rs`、`titlebar.rs`、`tab_strip.rs`、`titlebar/band.rs` | 标题栏高度 44/48pt、`set_chrome` insets（`chrome.rs:23,131`）；标题栏行（`titlebar.rs:83`）；统一 tab 条（`tab_strip.rs:105`）；旧通栏标题栏在 flat 下不挂载 |
| | `shell/view/regions.rs`、`window_slots.rs`、`safe_area.rs` | sidebar/home/draft/automations/settings 缓存区域与 `pin_to_main`；`window.top/right/bottom` 插件槽；安全区 |
| 侧边栏 | `shell/view/sidebar.rs` | `SIDEBAR_W=240`、`MIN=136`、`MAX=640`（`:33-35`）；`sidebar()` `:105`；`resize_handle` `:532`（8pt 不可见拖拽边，`SplitDragConfig` 限幅 `:550-556`）；拖动状态 `SIDEBAR_LIVE` `:258`；`effective_w` `:272`；`contents` `:355`（头行→4 动作行 `:462`→插件槽→`sidebar-list` `:488`→选择条→插件 footer） |
| | `shell/view/sidebar/dock.rs`、`pinned_area.rs`、`pins.rs`、`project_head.rs`、`section_head.rs`、`sections/`、`selection/`、`peek_chrome.rs` | 折叠/展开宽度（`dock.rs:221`，flat 时 `gap_room()=0`、列顶到窗口顶）；置顶会话与彩色分组；草稿/静音角标；项目组头；分区标题（H=28）；侧 tab 分组；多选批量删除；悬停 peek（flat 无阴影）与开关按钮 |
| | `shell/navigation/list.rs` | Recent 会话列表视图（flat 下左列不画横向分割线，动作区与列表间隔保持 `NAV_GAP`） |
| | `shell/navigation/{mod.rs,list.rs,layout_editor.rs,row.rs}`、`features/session-menu`、`features/projects` | 会话/项目/排序数据、Recent 列表渲染、行布局编辑器；右键菜单/重命名/删除；项目/Home 数据 |
| 标签页/分栏/面板 | `features/panels/src/lib.rs`、`view/region.rs`、`view/pane.rs`、`view/strip.rs`、`view/region/frame.rs`、`view/region/transition.rs`、`dock.rs` | `SessionPane`（side/split/bottom）；`side_region` `:294`；`pane_box` `:207`；`tab_bar` `:449`；`bottom_dock` `:407`；flat：`side_bleed()=0`、`card_radius()=0`、`col_bottom()=0`、`side-rule-left`、标签条高 36/1px 底线/`caption_pad`、底部停靠区贴边 + `bottom-rule`；`width.rs::{row_inset,row_gap}` flat 为 0 |
| | `features/panels/src/width.rs`、`state/mod.rs`、`resize.rs`、`drag.rs`、`tabs.rs`、`persist.rs` | 会话默认 600 / 最小 400、侧区最小 320、FIT 450/480/800、行 inset/gap 8（`width.rs:22-45`）；分割比 0.5、底部高 280/最小 120（`state/mod.rs:38-42`）；拖拽状态机；持久化 `ui.json` |
| | `crates/opencode-ui/src/tab.rs`、`sidebar/sections/`、`titlebar.rs`、`tab_strip.rs` | 顶 tab 与侧 tab（`TabLayout{Horizontal,Vertical}` 在 `features/settings/src/types.rs:38`）；`tab.rs:14` 仅中键关闭手势 |
| | `apps/desktop/src/shell/panels.rs`、`shell/view/regions.rs` | 桌面宿主适配（`panels.rs:1,720`）；Home/Draft/Automations 页面区域（`regions.rs:118,131,155`）；`surfaces/` 各 surface（browser、terminal、files、review、glitch 等）为面板内容 |
| 会话视图 | `crates/session-view/src/{timeline/,turns/,tools/,composer/,dock/,jump/,images/,media/,disclosure/,genui/}` | 入口 `read_only`/`timeline_area`/`overlays`（`lib.rs:105-124`）；diff 工具卡 13px 等宽/24px 行（`tools/diff.rs:1`）；composer 最大高 180pt（`composer/mod.rs:29`、`dock()` `:390`）；dock 表单替换 composer |
| | `apps/desktop/src/shell/view/session.rs` | `session_page` `:35`；`session_body` `:70`；`page` `:395` = `timeline-stack`（`session-header-overlay` `:334`）+ `composer_dock_with` `:391` |
| | `apps/desktop/src/shell/view/composer/toolbar.rs`、`shell/view/header/plugins.rs` | 平面外壳会话页把原生 `context` 用量控件从主区顶行移到 composer 工具行右端（mic/send 左侧）：`context_in_composer` / `composer_context_usage` / `composer_context_stamp`；`toolbar.rs` 的 `ContextSlot`（Full/Ring/Hidden）与 `fold_needs`/`folds` 预算，窄列不溢出 |
| | `crates/opencode-ui/src/style.rs` | 度量常量 `CONTENT_W=696`（`:139`）、`DOCK_SIDE=12`（`:143`）、`HEADER_H=48`（`:326`）、`BUBBLE_MAX=570.5`（`:342`） |
| 浮层/对话框 | `crates/opencode-ui/src/dialog.rs`、`widgets.rs` | `DialogSize` `:28`：`Normal(480×368)`、`Tall(480×600)`、`Large(680×600)`、`XLarge(880×680)`、`Fullscreen`；禁止自定宽高，用 `widgets::sized`/`sized_modal`（`widgets.rs:185,197`）；守门 `scripts/dialog-size.sh` |
| | `opencode-ui/src/popover/mod.rs`、`popup/mod.rs`、`sheet.rs`、`panel_chrome.rs`、`toast/` | popover（MENU/LIST 两种 Look，`:60`）；popup 菜单族；底部抽屉 `sheet.rs:41`；面板框（48px 栏、28px 行，`panel_chrome.rs:14`）；toast 族 |
| | `apps/desktop/src/shell/overlays.rs`、`apps/desktop/src/dialogs/`、`features/switcher/src/lib.rs` | 浮层层序/键带/Escape 带；桌面对话框外壳；切换器 `dialog.switcher`（`lib.rs:64`，视图 `view.rs:88`，项目版 `project/view.rs:95`） |
| 设置页 | `features/settings/src/shell.rs` | 两栏；flat：全高左导航轨（240–256，pl 16）+ 1px `settings-nav-rule` + 独立滚动内容列；非 flat：≥1008pt 居中 1056（256 导航+728 内容），800pt 起导航 240，<800 顶部工具栏+页面菜单（`:1-5`）；四组 `groups_with` `:69`（app / workspace / tools / last） |
| | `features/settings/src/lib.rs`、`pages/route.rs`、`rows.rs`、`pages/subtabs.rs`、`pages/*.rs` | 页面枚举 `route.rs:12`、共用行/卡片、子 tab、各页面实现（`appearance.rs` 等） |
| | `shell/view/regions.rs:165`、`shell/view/settings_window.rs:24`、`dialogs/settings/mod.rs` | 内嵌设置区域、独立设置窗口（flat：贴边、0 圆角、无阴影、标题栏下 1px 线）、宿主适配 |

### 2.3 修改场景 → 文件

| 想改什么 | 改哪里 |
| --- | --- |
| 侧边栏宽度/位置/折叠 | `apps/desktop/src/shell/view/sidebar.rs`（常量、`resize_handle`、layout）+ `sidebar/dock.rs`、`peek_chrome.rs`；右侧面板列宽 `features/panels/src/width.rs`、`state/mod.rs`、`view/region.rs` |
| 标签页 / 分栏 / 面板 | `titlebar.rs` / `tab_strip.rs`、`sidebar/sections/`、`features/panels/src/{view/region.rs,view/pane.rs,view/strip.rs,width.rs,tabs.rs,state/mod.rs}`；左右贴边顺序 `shell/view/mod.rs:627-676`、`:685-736` |
| 整体窗口框架 | `shell/view/mod.rs`（`app`/`shell`）、`chrome.rs`、`titlebar.rs`、`safe_area.rs`、`window_slots.rs`、`regions.rs`；颜色/字体在 `opencode-ui/src/{palette.rs,style.rs}` |
| 设置页布局 | `features/settings/src/shell.rs`、`pages/route.rs`、`rows.rs`、`pages/<x>.rs` |
| 新增/调整面板或对话框 | 面板：`features/panels` + `surfaces/` 注册（`kernel.rs:257` 等）；对话框：`opencode-ui/src/dialog.rs` + `widgets::{sized,sized_modal}`，在 `kernel.rs` 或功能 crate 注册 overlay 层（`shell/overlays.rs`），样式复用 `panel_chrome.rs`、`sheet.rs`、`popover/mod.rs` |
| 会话时间线 / 输入框布局 | `crates/session-view/src/{timeline,composer,dock}/`、`apps/desktop/src/shell/view/session.rs`、`opencode-ui/src/style.rs` 度量常量 |

### 2.4 地图内对应节点（查法示例）

```powershell
graphify def "packages/desktop/apps/desktop/src/shell/view/sidebar.rs:sidebar"
graphify def "packages/desktop/apps/desktop/src/shell/view/mod.rs:shell"
graphify query "sidebar width resize handle" --budget 800
```

相关社区：`desktop shell · window frame`（C63）、`desktop shell · titlebar`（C1047）、`desktop shell · tab strip`（C137）、`desktop shell · sidebar navigation`（C168）、`desktop shell · narrow layout`（C433）、`desktop shell · home grid`（C119）、`desktop shell · overlay layers`（C899）、`panels · pane dispatch`（C169）/ `panels · sizing & zones`（C182）/ `panels · key handling`（C124）/ `panels · close lifecycle`（C458）、`session-view · markdown style`（C475）、`settings · shell & catalog`（C36）、`settings · appearance & overlays`（C7）、`desktop surfaces · terminal dock`（C25）/ `review diff`（C55）。

---

## 3. 组件样式与动效（Style & Motion）

### 3.1 设计系统基础（`crates/opencode-ui`，零 `session-view` 依赖）

| 文件 | 职责与关键位置 |
| --- | --- |
| `crates/opencode-ui/src/style.rs` | 全局字体排版常量 `UI/UI_MED/UI_SMALL`（Inter 13px/440/530）、`MD`、`BUBBLE`、`H1-H3`、`MD_H[4]`（`:19-33`）；`CODE`/`TOOL_CODE`（等宽 13/440，lh 20，`:87-90`）；间距/布局：`CONTENT_W=696`（`:139`）、`DOCK_SIDE=12`（`:143`）、`COMPOSER_RADIUS=10`（`:148`）、`HEADER_H=48`（`:326`）、`sides()` 48/窄窗 32（`:329`）、`BUBBLE_MAX=570.5`（`:342`）、`NESTED_GAP=8`/`ROW_GAP=4`（`:374-377`）；嵌套轨道（`:389-414`）；`INSTANT`/`HOVER_FADE=INSTANT`（`:14-16`）；`eased_fade`（`:682`）；`activity_ring`/`busy_glyph` 软件渲染降级（`:594-638`）；`turn_icon_spring`（`:300`）；`cached_extents`/`baseline_shift`（`:94-129`）；内联图标（`:156,164,359`）。平面外壳：`set_flat`/`flat()` 与圆角助手 `container_radius`（flat→0）/`control_radius`（flat→6）/`badge_radius`（flat→4）（`:216-235` 附近）；圆角没有统一 token 文件，按组件常量分布 |
| `crates/opencode-ui/src/palette.rs` | `Pal`（bg/layer/text/border/hover/shadow，`:13-127`）、`V2` 语义色（`:146`）、`build()`（`:484`）、`elevation()`（`:595`）、`pal()`/`kit()`（`:720,740`）；`Elevate::elevate` 在 flat 下 no-op；`SurfaceEdge::{surface_edge,surface_edge_color}` 在 flat 下改为 1pt `p.border`（浮层纯色底 + 1px 边框），非 flat 保持原 elevation 阴影 |
| `crates/opencode-ui/src/glass.rs` | 磨砂 HUD：`HudSurface::{Solid,Frosted}`（`:15`）、`GlassTier::{Pill,Composer,Popover,Menu}`（`:25`）、`GlassScope`（`:35`）、`tint()`（`:111`）、`blur_for()`（`:129`）、`apply()`（`:145`）、`apply_menu()`（`:184`）、`palette()`（`:191`）。约束：禁止持久 `.backdrop_blur()`，仅瞬态浮层（`packages/desktop/AGENTS.md` 与 `ARCHITECTURE.md`）；平面外壳下 `focus_mode::resolve_hud` 恒取 `Solid`，无毛玻璃 |
| `crates/opencode-ui/src/style/table.rs` | `apply_table_look`（`:17`）：Markdown 表 ConsoleV2 双层环、`layer1/bg_base`、内边距 12/9，glass 下半透明环 |
| `crates/opencode-ui/src/readability.rs` | 高可读模式：字号/行高/字重/表格外观；`TableLook`（`:12`）、`set_frame`（`:136`） |
| `crates/opencode-ui/src/one_line.rs`、`keycap.rs`、`tooltip.rs` | 单行标题（`:9`）；键帽（`LABEL_MD` `:18`、`cap()` `:390`）；11pt 紧凑提示（`COMPACT_PADDING=(6,4)` `:13`、`compact_text_style` `:45`） |
| `crates/opencode-ui/src/dialog.rs`、`sheet.rs`、`toast/`、`popover/`、`popup/` | `DialogSize` 四档+全屏（`dialog.rs:28`，`TITLE` `:90`）；抽屉 0.24s 入 / 0.2s 出（`sheet.rs:14-16`）；toast、popover（`motion.rs` 114 行）、popup 浮层组件族 |
| `crates/opencode-ui/src/field_selection.rs`、`tab.rs`、`panel_chrome.rs`、`portal.rs` | 文本域选中色；中键关闭手势；面板框（48px 栏、28px 行）；浮层 portal |
| `crates/session-view/src/style.rs` + `style/{diff,heading,outline,reasoning,wrap}.rs` | 时间线 Markdown/思考披露封装（`REPLY_DIALECT` `:42`、`markdown_styled` `:56`），token 从 opencode-ui 再导出；diff 代码块分派（`diff.rs:1`）；标题扫描（`heading.rs:1`）；构建助手（`outline.rs:1`）；思考折叠行（`reasoning.rs:74`）；代码换行与样式缓存（`wrap.rs:1,309`） |

### 3.2 字体与度量

- `apps/desktop/assets/fonts/`：`InterVariable.ttf`（UI 正文）、`CommitMono-{400,700}-{Regular,Italic}.otf`、`OpenMono-{Regular,Bold,Italic}.ttf` + `OpenMono-Icons.ttf`（等宽/终端/图标字形）。注：`style.rs:18` 注释写 Inter + IBM Plex Mono，与目录实物不符，以实物为准。
- `crates/opencode-ui/src/terminal_font.rs`：终端字体族解析，`TERMINAL_FALLBACK="OpenMono, OpenMono Icons"`（`:33`）、`interned_bytes()`（`:128`）。
- `crates/opencode-ui/src/metrics_cache.rs`：按 Rune `metrics_stamp` 的每线程有界缓存（`:1,19`）。
- 强制约束（`scripts/guardrails/`，由 `scripts/guardrails.ps1` / `guardrails.sh`、`run.mjs:31,33` 调度）：
  - `text-clip.mjs:1-14`：禁止 ① 等宽字 `lh/size<1.28` 配 `.truncate_fade`/`.live_text`；② 单行 `text_input`/`field` 的 `.single_line().truncate_fade()` 且行框 <20；③ 二维 `clip_fade_linear`/`clip_soft` 贴文字无垂直余量。豁免注释 `// text-clip: ok`。
  - `motion-check.mjs:1-23`：折叠 `.h(0.0)` 须用 `col()`；`.growth().virtual_rows()` 须配 `.whole_rows()`；28pt 触发器内 `Drum` 须 `.pad_y(TRIGGER_INSET=6)`；`.sticky_top()` 须不透明 `.fill()`；披露容器不设 `.gap(` 且开关态不改内边距。豁免 `// motion-check: ok`。
  - 其它：`dialog-size.mjs`（对话框只用 `DialogSize`）、`cursor-allow.mjs`（光标逐元素对齐官方，清单 `scripts/cursor-allow.txt`）、`private-strings.mjs`。

### 3.3 图标与声音资源

- **主图标库**在外部 git crate `rune-theme-opencode`（`packages/desktop/Cargo.toml:143` 固定 rev `5f6a44b…`），以 `use rune_theme_opencode::icons as ic` 引用（`style.rs:10`）；app 内联 SVG 图标写在 `style.rs:156,164,359` 等。
- `crates/opencode-plugin-runtime/src/icons.rs:1-18` 的 `IconPool`（插件 `icons/<name>.svg` 512 项/4MiB、host 32、临时 256）与 `icons/theme.rs:1-5,17` 主题/回退图标——该 crate 不在本次图内。
- `packages/ui/src/icons/catalog.ts`、`registry.ts` 仅作官方对照与注释引用；`scripts/web-icons.mjs` 从 `rune-theme-opencode` 打包图标 JSON（wasm 用）。
- 应用图标：`apps/desktop/assets/icon/`、`icon-dev/`、`icon-prod/`（`icon.png/ico/icns`、`32x32`…`icon-1024.png`、`art-512.png` + `icon/build.py`）。
- 声音：`apps/desktop/assets/sounds/*.wav`（`alert-01..10`、`bip-bop-01..10`、`nope-01..12`、`staplebops-01..07`、`yup-01..06`），`crates/opencode-platform/build.rs:13,28,51` 构建期嵌入，`apps/desktop/src/workspace/system/sounds.rs:5,331,582` 播放与回退，设置项 `features/settings/src/prefs.rs:264`。

### 3.4 动效

- `crates/opencode-ui/src/roll.rs:1-4,14-41`：统一运动语法 `ROLL`/`SLIDE` 弹簧 `(0.36,0)`、`WORD_PAD=8`、`EDGE_X=12`、错峰 0.03；`drum.rs:1,61` 垂直滚字；`odometer.rs:1,11,30` 里程表数字；`go_meter.rs:1-3,170` Go 用量表；`popover/motion.rs`；`sheet.rs:14-16` 抽屉。
- `session-view` 侧：`line_reveal/`、`working/`、`arrivals.rs`、`disclosure/`、`fold/`；审计与示例：`apps/desktop/src/stories/motion_audit.rs`（社区 C678）、`stories/shell/session_motion.rs`。
- 降级规则：软件渲染档降帧/静态（`style.rs:594-638`）；悬停不做透明度渐隐（`HOVER_FADE=INSTANT`，`style.rs:14-16`）；`turn_icon_spring` 按渲染档切换（`style.rs:300`）。
- 改后必跑 `motion-check.mjs`（见 3.2）。

### 3.5 插件 UI（Psychoscript）

- `packages/desktop/plugins/rune-ui/plugin.toml:4`：「Generative UI：回复里的 ` ```ui ` 提纲渲染成原生 frames/rows/chats/facts/statuses」；`init.js:1-12` 用 `ctx.AddCodeBlock({id:"outline", languages:["ui"]})` 接管 ` ```ui ` 代码块，解析器与动画组件（`ui.genUi`）仍在宿主。
- 热重载：`--plugin-hot` 与 `--live` 由 `scripts/dev-fast.ps1:10,63`、`scripts/dev-fast.sh:169` 传入；`docs/fast-builds.md:10-20`（`--plugin-dir ./plugins --plugin-hot` 从磁盘加载内置插件）。
- 宿主：`apps/desktop/src/plugin_host/`（`mod.rs`、`ui/nodes.rs` 等，共 206 文件）；插件 `ui.<node>` 的 props 由 `scripts/guardrails/plugin-props.mjs` 对照契约 `contract.json` 校验。
- 按「Three-Lane Feature Rule」（`ARCHITECTURE.md`）：新对话框/面板/设置页等界面贡献优先走 Psychoscript 插件，再考虑 `features/*` 与 `crates/*`。

### 3.6 离屏验证（`--snap` / `--tree` / `--script` / `--fixture` / stories）

- 参数由 `apps/desktop/src/app.rs:183` 的 `arg(name)` 读取；`--fixture <json>` 在 `app.rs:279`（不传用内置 `FIXTURE`）。示例（`apps/desktop/README.md:6`）：
  `cargo run -p opencode-desktop -- --fixture apps/desktop/assets/fixture.json --scene session`
- 无头参数解析在 `apps/desktop/src/plugin_host/runtime/boot/adapter/headless.rs:70-87`：`--script`、`--inspect-socket`、`--snap`、`--tree`、`--plan`、`--html`、`--snap=`、`--tree=`；`--live --snap` 见 `headless.rs:6`。
- story 示例（`apps/desktop/src/session/composer/quote/card_stories.rs:5`）：`--playground 'Composer/Quote cards' --variant Three --snap out.png`。
- 组件故事书：`stories/mod.rs:1-6`（应用内 ⌘⇧D 打开、R 键重播）；`--scene` / `--list-scenes` 在 `stories/mod.rs:64`；规范顺序清单 `stories/order.rs`（146 项）；`STORY_LIST` 注册在 `stories/mod.rs:502`（各模块分散注册；README 称 111 条 story）。
- 适合看主题/布局的 story：`stories/shell/appearance.rs`、`shell/frosted.rs`、`shell/keycaps.rs`、`shell/background.rs`、`shell/menu.rs`、`shell/session_motion.rs`、`shell/update_pill.rs`、`prototypes/readability.rs`、`prototypes/tables.rs`、`composer/*`、`timeline/gallery.rs`、`timeline/find.rs`；`stories/order.rs` 是 story 清单（受 `tables-check.mjs` 校验）。
- 构建与运行（工作目录必须是 `packages/desktop`）：`pwsh scripts/dev-fast.ps1`（自动带 `--live --plugin-hot`）；或 `cargo run -p opencode-desktop -- ...`。**按仓库政策无自动化测试**，靠 fixture / story / live / `--snap` 验证。

### 3.7 修改场景 → 文件

| 想改什么 | 改哪里 |
| --- | --- |
| 组件样式（按钮/输入框/对话框/标签页/浮层） | `crates/opencode-ui/src/style.rs`（`field` `:315`）、`keycap.rs`、`tooltip.rs`、`dialog.rs`、`tab.rs`、`popover/`、`popup/`、`toast/`、`field_selection.rs`；颜色取 `palette.rs` 的 `Pal`；平面外壳圆角/边框见 `style::{container_radius,control_radius,badge_radius}`、`palette::SurfaceEdge`（分栏/面板等结构性容器 0pt；控件、卡片与弹出菜单/浮出面板/对话框/Toast 6pt；徽章 4pt；浮层纯色底 + 1px 边框、无阴影；遮罩与焦点环不变） |
| 全局间距/圆角/字体 | 常量在 `opencode-ui/src/style.rs:19-33,139-148,326-342`；颜色/主题见第 1 节；终端字体 `terminal_font.rs` + `assets/fonts`；表格 `style/table.rs` + `readability.rs` |
| 动效 | `roll.rs`、`odometer.rs`、`drum.rs`、`popover/motion.rs`、`sheet.rs`、`glass.rs`、`session-view/src/style.rs` 与 `disclosure/`、`line_reveal/`、`working/`；改后跑 `motion-check.mjs` |
| 图标 | 内联 SVG `style.rs` 与 `icons/theme.rs`；主目录在外部 `rune-theme-opencode`（本仓不能改）；插件图标 `plugins/<id>/icons/*.svg`；应用图标 `apps/desktop/assets/icon{,-dev,-prod}` + `build.py` |
| 声音 | `apps/desktop/assets/sounds/*.wav` + `crates/opencode-platform/build.rs:28` + `features/settings/src/prefs.rs:264` + `workspace/system/sounds.rs` |

### 3.8 地图内对应节点（查法示例）

```powershell
graphify def "packages/desktop/crates/opencode-ui/src/style.rs:CONTENT_W"
graphify def "packages/desktop/crates/opencode-ui/src/dialog.rs:DialogSize"
graphify query "glass frosted hud backdrop" --budget 600
```

相关社区：`opencode-ui · style & search field`（C154）、`opencode-ui · glass & backdrop`（C233）、`opencode-ui · keycap badges`（C549）、`opencode-ui · dialog widgets`（C67）、`opencode-ui · focus & popover state`（C3）、`opencode-ui · popover lists`（C53）、`session-view · code links & width`（C204）/ `markdown stream`（C356）/ `heading scan`（C310）/ `diff frame`（C1124）、`rune-ui plugin · genui outline`（C1213）、`desktop stories · story fixtures`（C0）/ `motion audit`（C678）。

---

## 4. 外观修改工作流（约定）

1. **先查**：读本文件对应板块 → `graphify def/callers/importers/query` 定位准确文件与行 → 必要时读源码。
2. **改动**：遵守 `packages/desktop/AGENTS.md` 与 `ARCHITECTURE.md` 的硬约束（无自动化测试、DialogSize、motion-check、text-clip、cursor-allow、文件与目录规模守门等）；界面贡献优先按 Three-Lane 规则（插件 → feature → crate）。改主题资产后按第 1.3 节重跑生成脚本。
3. **验证**：在 `packages/desktop` 下构建运行；用 `--snap` 生成改动前后 PNG、`--tree` 对比元素树，截图发给用户确认；改完运行 `pwsh scripts/guardrails.ps1`（或 `scripts/guardrails.sh`）。
4. **更新地图**：代码改动后回仓库根运行 `graphify update .`；文档改动请助手执行 `/graphify --update`。
5. **提交**：遵循仓库 conventional commit（如 `feat(desktop): ...`）提交到 `custom` 分支；不修改上游 `dev`。

---

## 5. 已知局限（如实记录）

- **图健康检查告警**：13,892 条悬空端点边、13,540 条 directed 折叠边 / 14,048 条 undirected 折叠边、3 条自环；另有 119 个代码文件未抽到符号（纯数据/宏导出等）。这是 Rust 大规模 AST 抽取的固有噪声，不影响按符号/文件查询。
- **社区与文件边界不完全一致**：社区由 Leiden/Louvain 聚类得到（1,294 个，其中 110 个过小的社区在报告中省略），单个文件的符号可能分散在多个社区；定位具体文件请以本文件表格与 `graphify def "路径:符号"` 为准。
- **弱连通**：报告显示约 10,041 个弱连通节点（多为仅有引用边的外部/存根符号）。
- **语义抽取覆盖**：仅 19 份说明文档（.md）走语义抽取（172,443 子代理 token），其余均为确定性 AST；代码与文档之间的 `semantically_similar_to` 边为模型推断，需核对。
- **范围外**：见 0.4 未纳入清单（尤其 `crates/opencode-plugin-runtime/src/theme.rs`、`packages/ui/src/icons`、i18n、`crates/opencode-kernel` 等）。
- **地图数据仅在本地**：`graphify-out/` 已加入 `.gitignore`；换机器后按 `.graphifyignore` 重新建图即可（可让助手执行 `/graphify`）。
