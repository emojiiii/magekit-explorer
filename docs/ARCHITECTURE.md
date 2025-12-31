# 架构设计：MageKit Explorer (Rust + GPUI)

本文档是"别让我后悔这个代码库"的蓝图：快速 UI、清晰分层、插件友好，且渲染路径中无阻塞 I/O。

## 1. 工作空间结构（多包管理）

```
magekit-explorer/
├── Cargo.toml                 # workspace 根配置
├── crates/
│   ├── magekit-app/           # 主应用（GPUI shell）
│   ├── magekit-core/          # 核心类型、配置、事件
│   ├── magekit-fs/            # 文件系统操作
│   ├── magekit-thumbnail/     # 缩略图生成（独立可复用）
│   ├── magekit-search/        # 搜索引擎（rg + tantivy）
│   └── magekit-plugins/       # 插件系统（manifest、registry）
└── docs/
```

### 各 crate 职责

| crate | 职责 | 依赖 |
|-------|------|------|
| `magekit-core` | FileEntry、配置、事件总线、错误类型 | 无外部大依赖 |
| `magekit-fs` | 目录列表、文件监听、复制/移动/删除 | magekit-core |
| `magekit-thumbnail` | 缩略图生成、缓存管理 | magekit-core, image, objc2 |
| `magekit-search` | rg 集成、tantivy 索引 | magekit-core |
| `magekit-plugins` | manifest 解析、ActionRegistry | magekit-core |
| `magekit-app` | GPUI UI、路由、组件 | 所有其他 crate |

## 2. 缩略图系统（magekit-thumbnail）

### 2.1 架构

```
┌─────────────────────────────────────────────────────────────┐
│                    ThumbnailService                         │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │ MemoryCache │  │ DiskCache   │  │ GeneratorPool       │  │
│  │ (LRU)       │  │ (~/.magekit │  │ (async workers)     │  │
│  │             │  │  /cache/    │  │                     │  │
│  │             │  │  thumbs/)   │  │ ┌─────────────────┐ │  │
│  └─────────────┘  └─────────────┘  │ │ ImageGenerator  │ │  │
│                                     │ │ (Rust native)   │ │  │
│                                     │ ├─────────────────┤ │  │
│                                     │ │ QuickLookGen    │ │  │
│                                     │ │ (macOS API)     │ │  │
│                                     │ └─────────────────┘ │  │
│                                     └─────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 生成策略

| 文件类型 | 生成器 | 说明 |
|----------|--------|------|
| 图片 (png/jpg/webp/gif/bmp) | `ImageGenerator` | Rust 原生，使用 `image` + `fast_image_resize` |
| HEIC/HEIF | `ImageGenerator` | 通过 `libheif-rs` 或回退到 QuickLook |
| RAW (CR2/NEF/ARW) | `QuickLookGenerator` | macOS API 支持好 |
| 视频 (mp4/mov/mkv) | `QuickLookGenerator` | 提取关键帧 |
| PDF/文档 | `QuickLookGenerator` | 渲染首页 |
| 其他 | 文件图标 | 使用系统图标 |

### 2.3 核心 API

```rust
// crates/magekit-thumbnail/src/lib.rs

pub struct ThumbnailService { /* ... */ }

impl ThumbnailService {
    /// 请求缩略图，返回 channel 接收结果
    pub fn request(&self, path: &Path, size: ThumbnailSize) -> ThumbnailHandle;

    /// 取消请求（用于滚动时取消不可见项）
    pub fn cancel(&self, handle: ThumbnailHandle);

    /// 批量请求（优化调度）
    pub fn request_batch(&self, requests: Vec<ThumbnailRequest>) -> Vec<ThumbnailHandle>;

    /// 清理缓存
    pub fn clear_cache(&self, scope: CacheScope);
}

pub enum ThumbnailSize {
    Small,   // 64x64
    Medium,  // 128x128
    Large,   // 256x256
    Preview, // 512x512
}

pub enum ThumbnailResult {
    Ready(ImageData),
    Pending,
    Failed(ThumbnailError),
    Cancelled,
}
```

### 2.4 缓存策略

- **内存缓存**：LRU，默认 100MB，存储解码后的图像数据
- **磁盘缓存**：`~/.magekit/cache/thumbnails/`，按文件哈希命名
- **缓存键**：`sha256(path + mtime + size)`
- **过期策略**：文件 mtime 变化时失效

## 3. 高层模块

### UI 层 (GPUI + gpui-component)
- `ui/shell`：窗口、应用菜单、路由、全局快捷键
- `ui/pages`：资源管理器、搜索、扩展、设置
- `ui/components`：文件表格/网格、侧边栏、预览面板、命令面板、提示消息

### 领域层（magekit-core）
- `navigation`：标签页/面板状态、历史记录、面包屑导航
- `files`：`FileEntry`、选择模型、排序、过滤
- `ops`：操作队列状态和事件

### 服务层
- `magekit-fs`：目录列表、文件元数据、文件监听、文件操作
- `magekit-thumbnail`：缩略图生成和缓存
- `magekit-search`：rg 流式搜索、tantivy 索引/搜索
- `magekit-plugins`：插件发现、manifest 解析、ActionRegistry

### 存储
- `config`：`~/.magekit/config.toml`
- `state`：`~/.magekit/state.json`（打开的标签页、上次位置）
- `index`：`~/.magekit/index/`（tantivy）
- `cache`：`~/.magekit/cache/`（缩略图）

## 4. 并发模型（无 UI 卡顿）

```
┌─────────────────┐
│   UI Thread     │  渲染 + 事件处理
│   (main)        │
└────────┬────────┘
         │ spawn / channel
         ▼
┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐
│ FS Worker Pool  │  │ Thumbnail Pool  │  │ Search Workers  │
│ (目录列表/操作) │  │ (缩略图生成)    │  │ (rg/tantivy)    │
└─────────────────┘  └─────────────────┘  └─────────────────┘
```

规则：
- UI 线程仅负责渲染和调度任务
- 任何耗时的 I/O 或解码操作绝不能在 `Render::render` 中运行
- 使用 channel 或 `cx.spawn` 与后台任务通信

## 5. 资源管理器页面架构

### 状态模型
```rust
pub struct ExplorerState {
    cwd: PathBuf,
    entries: Vec<FileEntry>,
    filtered_indices: Vec<usize>,  // 避免克隆
    sort: SortState,
    selection: SelectionModel,
    view_mode: ViewMode,           // List | Grid
    thumbnail_handles: HashMap<PathBuf, ThumbnailHandle>,
}
```

### UI 组合
- 侧边栏（收藏夹、卷）
- 主面板：
  - 工具栏（面包屑、搜索切换、视图切换）
  - 虚拟列表/网格（仅渲染可见行）
- 预览面板（可选）

### 缩略图加载流程
1. 虚拟列表计算可见范围
2. 对可见项请求缩略图
3. 滚动时取消不可见项的请求
4. 缩略图就绪时触发重绘

## 6. 搜索系统设计

### 6.1 查询管道
1. 解析用户查询为：文本 + 过滤器 + 范围
2. 并行运行引擎：
   - **流式**：`rg` 用于即时内容匹配
   - **索引**：Tantivy 用于快速重复查询
3. 合并和排序：按路径去重，优先精确匹配

### 6.2 Tantivy 索引模式
文档字段：
- `path`（存储，不分词）
- `name`（分词）
- `extension`（分词）
- `mtime`（u64 快速字段）
- `size`（u64 快速字段）
- `is_dir`（布尔快速字段）

索引规则：
- **默认：索引关闭**
- 用户明确选择索引根目录
- 通过文件系统监听器进行增量更新

## 7. 插件系统（v1 简化版）

v1 不实现 WebView 运行时，仅做准备工作：

### 7.1 ActionRegistry
```rust
pub struct ActionRegistry {
    actions: HashMap<ActionId, ActionDefinition>,
}

impl ActionRegistry {
    pub fn register(&mut self, action: ActionDefinition);
    pub fn get_for_context(&self, ctx: &ActionContext) -> Vec<&ActionDefinition>;
}
```

### 7.2 Manifest 解析
```rust
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub actions: Vec<ActionDeclaration>,
    pub permissions: Vec<Permission>,
}
```

### 7.3 v2 路线图
- WebView 运行时（WKWebView）
- JSON 桥接协议
- 权限执行
- 文件令牌系统

## 8. 错误处理和日志
- 使用结构化日志（`tracing`）
- 日志文件：`~/.magekit/logs/`
- 错误对用户可见，提供可操作的消息
- 索引损坏触发重建，而非崩溃

## 9. 测试策略

| 层级 | 测试类型 | 工具 |
|------|----------|------|
| magekit-core | 单元测试 | cargo test |
| magekit-fs | 单元测试 + 集成测试 | tempfile |
| magekit-thumbnail | 单元测试 + 基准测试 | criterion |
| magekit-search | 单元测试 + 集成测试 | tempfile |
| magekit-app | 手动测试 + 截图测试 | - |
