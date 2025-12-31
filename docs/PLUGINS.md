# 插件系统设计

## 概述

MageKit Explorer 的插件系统采用渐进式设计：
- **v1**：仅实现基础架构（ActionRegistry、Manifest 解析）
- **v2**：完整的 WebView 小程序运行时

本文档描述完整设计，但 v1 仅实现标记为 `[v1]` 的部分。

## 1. 设计原则

- 插件应该像**小程序**一样
- 可从**本地包**安装，以后可从**在线商店**安装
- 插件必须在**沙盒**中运行
- 插件**不能执行原生可执行文件**
- 插件**不能运行外部工具**

## 2. v1 实现范围

### 2.1 ActionRegistry `[v1]`

统一管理内置动作和未来的插件动作：

```rust
pub struct ActionRegistry {
    actions: HashMap<ActionId, ActionDefinition>,
}

pub struct ActionDefinition {
    pub id: ActionId,
    pub title: String,
    pub icon: Option<IconName>,
    pub when: ActionCondition,
    pub handler: ActionHandler,
}

pub enum ActionCondition {
    Always,
    Selection {
        min: usize,
        max: Option<usize>,
        extensions: Option<Vec<String>>,
        is_dir: Option<bool>,
    },
    Custom(Box<dyn Fn(&ActionContext) -> bool>),
}

impl ActionRegistry {
    pub fn register(&mut self, action: ActionDefinition);
    pub fn unregister(&mut self, id: &ActionId);
    pub fn get_for_context(&self, ctx: &ActionContext) -> Vec<&ActionDefinition>;
    pub fn execute(&self, id: &ActionId, ctx: ActionContext) -> Result<()>;
}
```

### 2.2 Manifest 解析 `[v1]`

```rust
#[derive(Debug, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub author: Option<String>,
    pub entry: Option<String>,  // v2: WebView 入口
    pub permissions: Vec<Permission>,
    pub actions: Vec<ActionDeclaration>,
}

#[derive(Debug, Deserialize)]
pub struct ActionDeclaration {
    pub id: String,
    pub title: String,
    pub icon: Option<String>,
    pub when: Option<WhenClause>,
}

#[derive(Debug, Deserialize)]
pub struct WhenClause {
    pub selection: Option<String>,  // "files" | "dirs" | "any"
    pub extensions: Option<Vec<String>>,
    pub min_count: Option<usize>,
    pub max_count: Option<usize>,
}
```

示例 `manifest.json`：
```json
{
  "id": "example-plugin",
  "name": "示例插件",
  "version": "0.1.0",
  "permissions": ["selection.read"],
  "actions": [
    {
      "id": "example-action",
      "title": "示例动作",
      "when": {
        "selection": "files",
        "extensions": ["txt", "md"]
      }
    }
  ]
}
```

### 2.3 扩展页面 `[v1]`

- 列出 `~/.magekit/plugins/` 下的已安装插件
- 显示插件信息（名称、版本、描述）
- 显示"禁用"状态（v1 不支持运行）
- 提供卸载功能

### 2.4 上下文菜单框架 `[v1]`

```rust
pub struct ContextMenuBuilder {
    registry: Arc<ActionRegistry>,
}

impl ContextMenuBuilder {
    pub fn build(&self, ctx: &ActionContext) -> Vec<MenuItem> {
        let actions = self.registry.get_for_context(ctx);
        // 分组：内置动作 | 分隔符 | 插件动作
        // ...
    }
}
```

---

## 3. v2 完整设计（参考）

以下内容在 v1 中**不实现**，仅作为设计参考。

### 3.1 架构

```
┌──────────────────────────────────────────────────────────────┐
│                      MageKit Explorer (Rust)                 │
│                                                              │
│  UI (GPUI)   ┌──────────────────────────────────────────┐    │
│              │ ActionRegistry / MenuRegistry             │    │
│              └──────────────────────────────────────────┘    │
│  Plugins      ┌──────────────────────────────────────────┐   │
│              │ PluginManager                             │   │
│              │ - install/update/enable                   │   │
│              │ - permissions enforcement                 │   │
│              │ - WebViewRuntime pool                     │   │
│              └──────────────────────────────────────────┘   │
│                       ▲                     │                │
│                       │ JSON-RPC            │ events         │
└───────────────────────┼─────────────────────┼────────────────┘
                        │                     │
              ┌─────────┴─────────┐     ┌─────┴─────────┐
              │ WKWebView sandbox │ ... │ WKWebView ...  │
              │ Plugin "app"      │     │ Plugin "app"   │
              └───────────────────┘     └───────────────┘
```

### 3.2 Bundle 格式

```
~/.magekit/plugins/<plugin_id>/
├── manifest.json
├── app/
│   ├── index.html
│   ├── main.js
│   └── styles.css
└── assets/
    └── icon.png
```

### 3.3 宿主 API 桥接

```js
// 插件 JS 中
const res = await magekit.invoke("ops.queueCopy", {
  from: fileRef,
  toDir: dirRef
});
```

传输协议：
- JS -> 宿主：`{ id, method, params }`
- 宿主 -> JS：`{ id, ok: true, result }` 或 `{ id, ok: false, error }`

### 3.4 权限模型

| 权限 | 说明 |
|------|------|
| `ui.actions.register` | 注册动作到菜单/命令面板 |
| `selection.read` | 读取选择的文件元数据 |
| `fs.read` | 读取文件内容（通过文件令牌） |
| `fs.write` | 写入文件（通过文件令牌） |
| `ops.queue` | 将文件操作加入队列 |
| `network.fetch` | 网络请求（需要白名单） |

### 3.5 文件安全

使用令牌而非原始路径：
```json
{ "fileRef": "file_9d3a..." }
```

插件只能操作用户选择的文件或显式授权的目录。

### 3.6 沙盒边界（macOS WKWebView）

- 禁用导航到任意来源
- 不允许 `file://` 访问
- 默认拒绝网络
- 每个插件隔离存储

---

## 4. 迁移路径

| 阶段 | 内容 |
|------|------|
| v1 | ActionRegistry + Manifest 解析 + 扩展页面（禁用状态） |
| v1.5 | 内置动作通过 ActionRegistry 管理 |
| v2 | WebView 运行时 + JSON 桥接 + 权限执行 |
| v2.5 | 插件商店 + 自动更新 |
