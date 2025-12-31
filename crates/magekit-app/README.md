# MageKit App - 重构计划

## 概述

本文档描述了 MageKit Explorer 应用的重构计划，目标是使用 `gpui-component` 组件库和 `gpui-router` 路由库来构建一个现代化的、支持主题切换的文件浏览器应用。

## 架构设计

### 整体布局

```
┌─────────────────────────────────────────────────────────┐
│  统一工具栏 (Unified Toolbar - 36px)                    │
│  - 拖拽区域 | 面包屑导航 | 搜索框 | 账户菜单             │
├──────────┬─────────────────────────────────────────────┤
│ 左侧导航 │                                              │
│ 工具栏   │  主内容区域（路由页面）                      │
│ (64px)   │                                              │
│          │  - Explorer (文件浏览器)                     │
│ - 浏览器 │  - Search (搜索)                             │
│ - 搜索   │  - Tasks (任务中心)                          │
│ - 任务   │  - Plugins (插件)                            │
│ - 插件   │  - Settings (设置)                           │
│ - 设置   │                                              │
│          │                                              │
├──────────┴─────────────────────────────────────────────┤
│  底部状态栏 (Footer - 28px)                             │
│  - 文件数量 | 选中项 | 操作状态 | 存储信息              │
└─────────────────────────────────────────────────────────┘
```

### Explorer 页面布局

```
┌─────────────────────────────────────────────────────────┐
│ 头部工具栏                                               │
│ - 导航按钮 (后退/前进/上级) | 面包屑 | 视图切换 | 操作  │
├──────────────────┬──────────────────┬──────────────────┤
│                  │                  │                  │
│  侧边栏          │  主文件列表      │  预览面板        │
│  (180-360px)     │  (可调整)        │  (240-600px)     │
│  可调整大小      │                  │  可调整大小      │
│                  │                  │                  │
│  - 收藏夹        │  - 列表视图      │  - 文件预览      │
│    • Home        │  - 网格视图      │  - 元数据        │
│    • Desktop     │  - 排序          │  - 快速查看      │
│    • Downloads   │  - 过滤          │                  │
│    • Documents   │                  │                  │
│    • Pictures    │  虚拟滚动列表    │                  │
│    • Music       │  支持大量文件    │                  │
│    • Videos      │                  │                  │
│                  │                  │                  │
│  - 快捷位置      │                  │                  │
│  - 最近访问      │                  │                  │
└──────────────────┴──────────────────┴──────────────────┘
```

## 依赖配置

### Cargo.toml 更新

```toml
[dependencies]
# 现有依赖
magekit-core = { workspace = true }
magekit-fs = { workspace = true }
magekit-thumbnail = { workspace = true }
magekit-search = { workspace = true }
magekit-plugins = { workspace = true }

gpui = { workspace = true }
tokio = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
anyhow = { workspace = true }
open = "5"

# 新增依赖
gpui-component = "0.3"
gpui-router = { git = "https://github.com/justjavac/gpui-router" }
rust-embed = "8"  # 用于嵌入资源文件
```

### Workspace Cargo.toml 更新

```toml
[workspace.dependencies]
# 新增
gpui-component = "0.3"
rust-embed = "8"
```

## 目录结构

```
crates/magekit-app/
├── Cargo.toml
├── README.md (本文件)
├── assets/                      # 资源文件
│   ├── icons/                   # SVG 图标
│   │   ├── folder.svg
│   │   ├── file.svg
│   │   ├── search.svg
│   │   ├── settings.svg
│   │   ├── plugin.svg
│   │   └── ...
│   └── themes/                  # 主题配置 (可选)
│       ├── light.json
│       └── dark.json
├── src/
│   ├── main.rs                  # 应用入口
│   ├── lib.rs                   # 库入口 (可选)
│   ├── app.rs                   # 主应用组件
│   ├── theme.rs                 # 主题定义
│   ├── assets.rs                # 资源管理
│   ├── state/                   # 状态管理
│   │   ├── mod.rs
│   │   ├── app_state.rs         # 全局应用状态
│   │   └── explorer_state.rs    # Explorer 状态
│   ├── pages/                   # 页面组件
│   │   ├── mod.rs               # 页面枚举和路由
│   │   ├── explorer.rs          # 文件浏览器页面
│   │   ├── search.rs            # 搜索页面
│   │   ├── tasks.rs             # 任务中心页面
│   │   ├── plugins.rs           # 插件管理页面
│   │   └── settings.rs          # 设置页面
│   ├── components/              # UI 组件
│   │   ├── mod.rs
│   │   ├── layout/              # 布局组件
│   │   │   ├── mod.rs
│   │   │   ├── unified_toolbar.rs  # 统一工具栏
│   │   │   ├── navigation.rs       # 左侧导航栏
│   │   │   └── footer.rs           # 底部状态栏
│   │   ├── file_list.rs         # 文件列表组件
│   │   ├── file_grid.rs         # 文件网格组件
│   │   ├── breadcrumb.rs        # 面包屑导航
│   │   ├── sidebar.rs           # 侧边栏
│   │   └── preview.rs           # 预览面板
│   └── window/                  # 窗口管理
│       ├── mod.rs
│       └── traffic_lights.rs    # macOS 红绿灯按钮
```

## 核心组件使用

### 1. Root 组件

Root 组件是应用的根容器，负责初始化主题系统和全局配置。

```rust
use gpui_component::Root;

// 在 main.rs 中
App::new().with_assets(Assets).run(|cx: &mut AppContext| {
    gpui_component::init(cx);

    cx.open_window(options, |cx| {
        cx.new_view(|cx| {
            Root::new(cx)
                .child(RootView::new(cx))
        })
    });
});
```

### 2. 主题系统

使用 gpui-component 的主题系统支持亮色/暗色模式切换。

**theme.rs**

```rust
pub mod theme {
    // 亮色主题
    pub const LIGHT_BG: u32 = 0xFFFFFF;
    pub const LIGHT_FG: u32 = 0x1F2937;
    pub const LIGHT_BORDER: u32 = 0xE5E7EB;

    // 暗色主题
    pub const DARK_BG: u32 = 0x1E1E1E;
    pub const DARK_FG: u32 = 0xE0E0E0;
    pub const DARK_BORDER: u32 = 0x3D3D3D;

    // 强调色
    pub const ACCENT: u32 = 0x3B82F6;
    pub const ACCENT_HOVER: u32 = 0x2563EB;
}
```

### 3. 按钮组件

使用 gpui-component 的 Button 组件。

```rust
use gpui_component::{
    button::{Button, ButtonRounded, ButtonVariant, ButtonVariants},
    Icon, IconName, Sizable, Size,
};

// 示例：导航按钮
Button::new("back-button")
    .icon(Icon::new(IconName::ChevronLeft).size_4())
    .rounded(ButtonRounded::Medium)
    .compact()
    .with_variant(ButtonVariant::Ghost)
    .with_size(Size::Small)
    .on_click(cx.listener(|view, _, _, cx| {
        view.go_back(cx);
    }))
```

### 4. 输入框组件

```rust
use gpui_component::input::{InputState, TextInput};

// 在组件中
pub struct SearchBar {
    input: Entity<InputState>,
}

impl SearchBar {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        Self { input }
    }

    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        TextInput::new(&self.input)
            .placeholder("搜索文件...")
            .on_input(cx.listener(|view, text, _, cx| {
                view.handle_search(text, cx);
            }))
    }
}
```

### 5. 列表组件

使用 gpui-component 的 List 组件显示文件列表。

```rust
use gpui_component::list::{List, ListDelegate, ListItem};

pub struct FileListDelegate {
    pub items: Vec<FileEntry>,
    pub selected: Option<IndexPath>,
    pub on_confirm: Option<Box<dyn Fn(&FileEntry) + 'static>>,
}

impl ListDelegate for FileListDelegate {
    type Item = ListItem;

    fn items_count(&self, _section: usize, _cx: &gpui::App) -> usize {
        self.items.len()
    }

    fn render_item(
        &self,
        ix: IndexPath,
        _window: &mut Window,
        _cx: &mut gpui::Context<List<Self>>,
    ) -> Option<Self::Item> {
        let item = self.items.get(ix.item)?;
        let is_selected = self.selected.as_ref() == Some(&ix);

        Some(
            ListItem::new(("file-item", ix.item))
                .selected(is_selected)
                .child(/* 文件项内容 */)
        )
    }
}
```

### 6. 虚拟列表

对于大量文件，使用虚拟列表提高性能。

```rust
use gpui_component::{v_virtual_list, VirtualListScrollHandle};

pub struct FileList {
    virtual_scroll_handle: VirtualListScrollHandle,
    items: Vec<FileEntry>,
}

impl Render for FileList {
    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        v_virtual_list(
            "file-list",
            self.virtual_scroll_handle.clone(),
            self.items.len(),
            |range, _window, _cx| {
                self.items[range]
                    .iter()
                    .map(|item| self.render_item(item))
                    .collect()
            },
        )
    }
}
```

### 7. 可调整大小的面板

```rust
use gpui_component::resizable::{h_resizable, resizable_panel, ResizableState};

pub struct ExplorerPage {
    resizable: Entity<ResizableState>,
}

impl ExplorerPage {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let resizable = cx.new(|_| ResizableState::default());
        Self { resizable }
    }

    fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
        h_resizable("explorer-panels", self.resizable.clone())
            .child(
                resizable_panel()
                    .size(px(200.0))
                    .size_range(px(180.0)..px(360.0))
                    .child(/* 侧边栏内容 */)
            )
            .child(
                resizable_panel()
                    .flex_1()
                    .child(/* 主文件列表 */)
            )
            .child(
                resizable_panel()
                    .size(px(300.0))
                    .size_range(px(240.0)..px(600.0))
                    .child(/* 预览面板 */)
            )
    }
}
```

### 8. 面包屑导航

```rust
use gpui_component::breadcrumb::{Breadcrumb, BreadcrumbItem};

fn render_breadcrumb(&self, path: &Path, cx: &mut ViewContext<Self>) -> impl IntoElement {
    let mut bc = Breadcrumb::new();

    for (i, component) in path.components().enumerate() {
        let name = component.as_os_str().to_string_lossy().to_string();
        bc = bc.item(
            BreadcrumbItem::new(("breadcrumb", i), name)
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.navigate_to_component(i, cx);
                }))
        );
    }

    bc
}
```

### 9. 图标组件

```rust
use gpui_component::{Icon, IconName};

// 文件夹图标
Icon::new(IconName::Folder)
    .size_5()
    .text_color(rgb(theme::ACCENT))

// 文件图标
Icon::new(IconName::File)
    .size_5()
    .text_color(rgb(theme::FG_SECONDARY))

// 自定义 SVG 图标
Icon::new(Icon::empty())
    .path("icons/custom-icon.svg")
    .size_5()
```

### 10. 弹出菜单

```rust
use gpui_component::popup_menu::PopupMenuExt;

Button::new("context-menu")
    .icon(Icon::new(IconName::MoreVertical))
    .popup_menu(move |menu, _window, _cx| {
        menu.menu("文件操作", |menu| {
            menu.item("打开", Box::new(|| {}))
                .item("重命名", Box::new(|| {}))
                .separator()
                .item("删除", Box::new(|| {}))
        })
    })
```

## 路由系统

使用 `gpui-router` 实现页面导航。

### 页面枚举

**pages/mod.rs**

```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageKind {
    Explorer,
    Search,
    Tasks,
    Plugins,
    Settings,
}

impl PageKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Explorer => "浏览器",
            Self::Search => "搜索",
            Self::Tasks => "任务",
            Self::Plugins => "插件",
            Self::Settings => "设置",
        }
    }

    pub fn icon(&self) -> IconName {
        match self {
            Self::Explorer => IconName::Folder,
            Self::Search => IconName::Search,
            Self::Tasks => IconName::ListTodo,
            Self::Plugins => IconName::Puzzle,
            Self::Settings => IconName::Settings,
        }
    }

    pub fn all() -> Vec<PageKind> {
        vec![
            Self::Explorer,
            Self::Search,
            Self::Tasks,
            Self::Plugins,
            Self::Settings,
        ]
    }
}
```

### 路由实现

**app.rs**

```rust
pub struct RootView {
    current_page: PageKind,
    focus_handle: FocusHandle,

    // 页面实例
    explorer: Entity<ExplorerPage>,
    search: Entity<SearchPage>,
    tasks: Entity<TasksPage>,
    plugins: Entity<PluginsPage>,
    settings: Entity<SettingsPage>,
}

impl RootView {
    pub fn new(cx: &mut ViewContext<Self>) -> Self {
        let focus_handle = cx.focus_handle();

        Self {
            current_page: PageKind::Explorer,
            focus_handle,
            explorer: cx.new_view(|cx| ExplorerPage::new(cx)),
            search: cx.new_view(|cx| SearchPage::new(cx)),
            tasks: cx.new_view(|cx| TasksPage::new(cx)),
            plugins: cx.new_view(|cx| PluginsPage::new(cx)),
            settings: cx.new_view(|cx| SettingsPage::new(cx)),
        }
    }

    pub fn navigate_to(&mut self, page: PageKind, cx: &mut ViewContext<Self>) {
        if self.current_page != page {
            self.current_page = page;
            cx.notify();
        }
    }

    fn render_active_page(&self, _window: &mut Window, _cx: &mut ViewContext<Self>) -> AnyElement {
        match self.current_page {
            PageKind::Explorer => self.explorer.clone().into_any_element(),
            PageKind::Search => self.search.clone().into_any_element(),
            PageKind::Tasks => self.tasks.clone().into_any_element(),
            PageKind::Plugins => self.plugins.clone().into_any_element(),
            PageKind::Settings => self.settings.clone().into_any_element(),
        }
    }
}
```

## 页面组件详细设计

### Explorer 页面

**功能：**
- 文件浏览和导航
- 列表/网格视图切换
- 文件操作（复制、粘贴、删除、重命名）
- 文件预览
- 排序和过滤
- 拖拽支持

**使用的 gpui-component 组件：**
- `Button` - 工具栏按钮
- `TextInput` - 搜索框
- `List` / `VirtualList` - 文件列表
- `Breadcrumb` - 路径导航
- `Resizable` - 可调整大小的面板
- `Icon` - 文件图标
- `PopupMenu` - 右键菜单

### Search 页面

**功能：**
- 全文搜索
- 文件名搜索
- 高级过滤
- 搜索历史

**使用的 gpui-component 组件：**
- `TextInput` - 搜索输入
- `List` - 搜索结果列表
- `Button` - 过滤按钮
- `Checkbox` - 搜索选项

### Tasks 页面

**功能：**
- 显示文件操作任务
- 任务进度
- 任务历史
- 取消/暂停任务

**使用的 gpui-component 组件：**
- `List` - 任务列表
- `ProgressBar` - 进度条
- `Button` - 操作按钮

### Plugins 页面

**功能：**
- 插件列表
- 插件安装/卸载
- 插件配置

**使用的 gpui-component 组件：**
- `List` - 插件列表
- `Button` - 操作按钮
- `Switch` - 启用/禁用开关

### Settings 页面

**功能：**
- 应用设置
- 主题切换
- 快捷键配置
- 外观设置

**使用的 gpui-component 组件：**
- `Switch` - 开关选项
- `Select` - 下拉选择
- `TextInput` - 文本输入
- `Button` - 保存按钮

## 主题切换实现

```rust
use gpui_component::theme::{Theme, ThemeMode};

pub struct AppState {
    pub theme_mode: ThemeMode,
}

impl AppState {
    pub fn toggle_theme(&mut self, cx: &mut AppContext) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        cx.refresh();
    }
}

// 在设置页面中
Button::new("toggle-theme")
    .label("切换主题")
    .on_click(cx.listener(|_, _, _, cx| {
        cx.update_global::<AppState, _>(|state, cx| {
            state.toggle_theme(cx);
        });
    }))
```

## 资源管理

使用 `rust-embed` 嵌入资源文件。

**assets.rs**

```rust
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "assets/"]
pub struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        Self::get(path)
            .map(|f| Some(f.data))
            .ok_or_else(|| anyhow::anyhow!("找不到资源: \"{}\"", path))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(Self::iter()
            .filter_map(|p| {
                if p.starts_with(path) {
                    Some(gpui::SharedString::from(p.to_string()))
                } else {
                    None
                }
            })
            .collect())
    }
}
```

## macOS 特定功能

### 红绿灯按钮

**window/traffic_lights.rs**

```rust
pub struct TrafficLightsHook {
    horizontal_offset: Pixels,
    toolbar_height: Pixels,
    visible: bool,
}

impl TrafficLightsHook {
    pub fn new() -> Self {
        Self {
            horizontal_offset: px(9.0),
            toolbar_height: px(36.0),
            visible: true,
        }
    }

    pub fn apply(&self, options: &mut WindowOptions) {
        options.titlebar = Some(TitlebarOptions {
            title: Some("MageKit Explorer".into()),
            appears_transparent: true,
            traffic_light_position: Some(Point {
                x: self.horizontal_offset,
                y: (self.toolbar_height - px(16.0)) / 2.0,
            }),
        });
    }
}
```

## 重构步骤

1. **准备阶段**
   - [ ] 更新 Cargo.toml 依赖
   - [ ] 创建 assets 目录和图标文件
   - [ ] 创建新的目录结构

2. **核心组件**
   - [ ] 实现 theme.rs
   - [ ] 实现 assets.rs
   - [ ] 实现 app.rs (RootView)
   - [ ] 实现页面枚举 (pages/mod.rs)

3. **布局组件**
   - [ ] 实现 unified_toolbar.rs
   - [ ] 实现 navigation.rs
   - [ ] 实现 footer.rs

4. **页面组件**
   - [ ] 重构 Explorer 页面
   - [ ] 实现 Search 页面
   - [ ] 重构 Tasks 页面
   - [ ] 实现 Plugins 页面
   - [ ] 实现 Settings 页面

5. **UI 组件**
   - [ ] 重构 file_list.rs 使用 List 组件
   - [ ] 实现 file_grid.rs
   - [ ] 实现 breadcrumb.rs
   - [ ] 重构 sidebar.rs
   - [ ] 实现 preview.rs

6. **集成和测试**
   - [ ] 集成所有组件
   - [ ] 测试主题切换
   - [ ] 测试路由导航
   - [ ] 测试文件操作
   - [ ] 性能优化

7. **清理**
   - [ ] 删除旧的组件文件
   - [ ] 更新文档
   - [ ] 代码审查

## 参考资源

- [gpui-component 文档](https://longbridge.github.io/gpui-component/)
- [gpui-router GitHub](https://github.com/justjavac/gpui-router)
- [nohrs 项目](https://github.com/nohrs/nohrs) - 参考实现
- [GPUI 文档](https://www.gpui.rs/)

## 注意事项

1. **性能优化**
   - 使用虚拟列表处理大量文件
   - 延迟加载缩略图
   - 使用 Entity 而不是 View 来减少重新渲染

2. **主题一致性**
   - 所有颜色使用 theme.rs 中定义的常量
   - 支持亮色/暗色模式
   - 保持与 gpui-component 主题系统的兼容性

3. **可访问性**
   - 键盘导航支持
   - 焦点管理
   - 屏幕阅读器支持

4. **错误处理**
   - 优雅的错误提示
   - 操作失败回滚
   - 日志记录

5. **国际化**
   - 预留国际化接口
   - 使用常量定义所有文本
