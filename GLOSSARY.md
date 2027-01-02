# OpenCode (Rune) Desktop

opencode 的桌面客户端 **OpenCode (Rune)** 用 Rust 在 Rune 上重写，原生桌面版与 WebGPU 浏览器版共用同一套界面实现。本术语表先沉淀其**外观**（主题配色、布局结构、组件样式与动效）相关的核心术语。

## 产品与外观

**OpenCode (Rune)**:
opencode 的桌面应用，提供原生桌面版与 WebGPU 浏览器版，二者共用同一套界面与交互实现。
_Avoid_: Electron 版、旧桌面端、packages/app、Rune 引擎

**Appearance**:
**OpenCode (Rune)** 界面外观的总称，由 **Theme**、布局结构与组件样式/动效三部分组成。
_Avoid_: 皮肤、UI 美化、换肤

## 主题配色

**Theme**:
用户在「设置 › 外观 › 主题」中选择的配色方案；每套 **Theme** 为明、暗两种模式各定义一组 **Theme token**。
_Avoid_: 皮肤、配色方案、颜色主题

**Theme token**:
**Theme** 中带语义名称的颜色角色（如背景、正文、强调、语法高亮），是视图取色的最小单位。
_Avoid_: 颜色变量、色值

**Palette**:
当前生效的 **Theme** 解析后得到的颜色表，视图绘制时通过 **Palette** 按 **Theme token** 取色。
_Avoid_: 色板、调色盘

**Custom theme**:
用户放在本地主题目录中的自定义 **Theme**；与内置主题、插件主题一同出现在主题列表中，同 id 时按来源优先级覆盖。
_Avoid_: 用户主题、自定义皮肤

**Plugin theme**:
由 Psychoscript 插件贡献的 **Theme**，在主题来源中优先级最高。
_Avoid_: 插件配色、扩展主题

## 布局与组件

**Shell**:
**OpenCode (Rune)** 窗口的常驻框架，包含 **Sidebar**、主内容区、**Panel** 列、底部停靠区与 **Overlay** 层。
_Avoid_: 布局框架、外框、框架

**Sidebar**:
窗口左侧的导航栏，承载新建/主页/搜索等动作行、会话列表或 **Tab strip**（标签模式），以及插件槽与页脚。
_Avoid_: 左边栏、导航菜单

**Tab strip**:
统一渲染标签页的条带，可位于窗口顶部或 **Sidebar** 中（顶/侧两种标签布局共用同一实现）。
_Avoid_: 标签栏、页签栏

**Panel**:
可停靠在主内容区右侧或窗口底部的分栏容器，内含一个或多个 **Surface** 标签页，可拖拽调整尺寸。
_Avoid_: 侧栏、抽屉、分屏

**Surface**:
**Panel** 中承载具体内容类型的界面区域（如终端、浏览器、文件、审阅、会话时间线）。
_Avoid_: 页面、视图、面板内容

**Overlay**:
浮在 **Shell** 之上的界面层（弹出菜单、切换器、对话框、通知等），按固定层序与按键优先级叠放。
_Avoid_: 弹窗层、浮窗

**Flat shell**:
**OpenCode (Rune)** 在 Windows 宽屏侧边标签窗口采用的外观：**Full-height columns**、**Column header**、**1px rule**，无浮起阴影与毛玻璃；分栏与面板等结构性容器取 **Container radius**，按钮、输入框、标签、卡片以及弹出菜单、浮出面板、对话框、Toast 取 **Control radius**，浮层为纯色底加 1px 边框。
_Avoid_: 极简皮肤、新布局、平面主题

**Full-height columns**:
**Shell** 的 **Sidebar**、主内容区与 **Panel** 列都从窗口顶边开始、各自拥有一条 **Column header**，列间以 **1px rule** 贯穿到底的布局；侧栏收起后左列归零，主内容区顶到窗口左缘，**Sidebar** 的应用菜单与侧栏开关并入主内容区的 **Column header**。
_Avoid_: 通栏布局、全高侧栏、无标题栏

**Column header**:
**Flat shell** 中每一列自己的 36pt 顶部行：**Sidebar** 为应用菜单与侧栏开关（下方不画分割线），主内容区为会话标题与摘要/审查切换，**Panel** 列为面板标签条、新建标签与 Full panel 按钮；主内容区与 **Panel** 列的 **Column header** 底部各以 **1px rule** 与列内容分开。
_Avoid_: 标题栏、顶栏、列头

**1px rule**:
**Flat shell** 中用于结构分区的 1px 直线，取主题的边框色；只用于列间竖线、主内容区 **Column header** 下方、**Panel** 列顶行/标签条下方、底部停靠区上方、设置页导航与内容之间；**Sidebar** 列内不画横向分割线，消息之间或列表行之间也不画线。
_Avoid_: 分隔条、网格线、阴影线

**Container radius**:
**Flat shell** 中结构性容器（分栏、主内容区、**Panel** 列、**Sidebar**、内嵌设置等）的圆角：0pt，即直角。
_Avoid_: 直角风格、方角

**Control radius**:
**Flat shell** 中按钮、输入框、标签、卡片以及弹出菜单、浮出面板、对话框、Toast 等浮层的圆角：6pt；徽章与小指示器为 4pt。
_Avoid_: 统一圆角、小圆角

**Dialog size**:
对话框的预设尺寸档位（Normal、Tall、Large、XLarge、Fullscreen）；对话框必须选用档位，不得自定宽高。
_Avoid_: 弹窗大小、窗口尺寸

**Story**:
随应用内置的界面场景，用固定数据展示某个页面或组件的状态，可在没有真实会话时单独渲染查看。
_Avoid_: 测试用例、演示页、示例页面

**Psychoscript plugin**:
用 Psychoscript（CommonJS 风格 JS）编写的内置插件，可热重载并贡献界面（对话框、面板、设置页、代码块渲染等），无需重新编译 Rust。
_Avoid_: 扩展、脚本、JS 插件

## 构建与验证

**Offscreen snapshot (`--snap`)**:
应用将指定 **Story** 或场景离屏渲染为 PNG 的能力，用于观察和对比外观修改前后的效果。
_Avoid_: 截图工具、截屏

**Element tree (`--tree`)**:
应用导出的当前界面元素层级结构，用于核对布局与组件结构。
_Avoid_: DOM 树、HTML 结构

## 分叉与上游同步

本 fork（`custom` 分支）只做桌面端应用的**外观改动**，并按「不冲突的直接同步、冲突的由用户逐项选择」跟随上游 `anomalyco/opencode`。规则见 `AGENTS.md` 与 `docs/agents/upstream-sync.md`，决策记录见 `docs/adr/0001-appearance-only-fork-and-upstream-sync.md`。

**上游同步（Upstream sync）**:
用户发话「同步上游」后，把 `upstream/dev` 的新提交并入 `custom` 的整套流程：无**语义重叠**的**直接同步**，有**冲突**的逐项报告并由用户选择，**暂不同步**的撤销并记入清单；平时开工只做只读检查与提醒。
_Avoid_: 跟随更新、拉取上游、合并上游

**外观改动（Appearance change）**:
本 fork 对桌面端应用 **OpenCode (Rune)** 唯一常规的产品改动类型：界面结构、布局、主题配色、组件样式、字体、图标/文案、动效，以及为实现它们所必需的默认值与交互调整；不含数据处理、协议、会话与模型运行等核心行为。范围限 `packages/desktop/**` 及桌面端直接消费的共享主题/样式资源。
_Avoid_: 皮肤修改、UI 美化、功能改动

**基础适配例外（Build/platform exception）**:
为使本 fork 能在某平台构建或运行而必需、但不属于 **外观改动** 的产品代码修改（如 Windows 编译修复）；须事先经用户确认，并登记在 `docs/agents/upstream-sync.md` 的「已确认构建/平台例外」清单中。
_Avoid_: 顺手修复、临时补丁、技术债

**既有例外（Existing exception）**:
本规则生效前已在 `custom` 上的非 **外观改动** 提交；不追溯、原样保留，登记在 `docs/agents/upstream-sync.md` 的「既有例外」清单中。
_Avoid_: 历史遗留、白名单

**fork 维护（Fork maintenance）**:
对本 fork 自有文档、术语表、ADR、同步报告、暂不同步清单与助手/仓库配置的维护；不受「仅外观」限制，但只限文档与配置类改动，并在提交说明中写明用途。
_Avoid_: 杂项提交、文档改动

**上游更新（Upstream update）**:
`upstream/dev` 上尚未进入 `custom` 的提交。

**语义重叠（Semantic overlap）**:
一条**上游更新**与本 fork 的某项**外观改动**、**基础适配例外**或**既有例外**涉及同一文件、同一界面区域或同一功能点，无论 git 能否自动合并成功；fork 维护类文档/配置改动本身不构成语义重叠（若 rebase 时出现文本冲突，则中止并改列为**冲突**）。

**冲突（Conflict）**:
与本 fork 的某项**外观改动**、**基础适配例外**或**既有例外**存在**语义重叠**的上游提交，以及**暂不同步**清单中的每一条；即使 git 能自动合并成功也算。冲突项须在**上游同步**时逐条列出，由用户三选一：「同步并保留本 fork 做法」「同步但放弃本 fork 对应做法」或「**暂不同步**」。
_Avoid_: 文本冲突、合并冲突

**直接同步（Clean sync）**:
对与任何**外观改动**、**基础适配例外**、**既有例外**都无**语义重叠**的上游提交（fork 维护类文档/配置改动默认直接同步），在**上游同步**时不经询问直接并入 `custom`。
_Avoid_: 自动同步、无冲突合并

**暂不同步（Deferred）**:
用户在**冲突**项上的选择之一：保留本 fork 当前的外观与做法，不收该条上游更新；`custom` 在最新上游之上撤销该提交，记入 `docs/agents/deferred-upstream.md`，并在下次**上游同步**时再次请用户决定。
_Avoid_: 跳过、拒绝更新、回滚
