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
