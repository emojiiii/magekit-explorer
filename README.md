# MageKit Explorer

一个现代化的文件管理器，使用 Rust + GPUI 构建，专为高级用户设计。

## 特性

- **快速**：虚拟化列表，UI 永不阻塞
- **键盘优先**：命令面板 + 一致的快捷键
- **高效缩略图**：Rust 原生图片处理 + macOS QuickLook 集成
- **强大搜索**：ripgrep 流式搜索 + Tantivy 索引
- **可扩展**：插件系统（v2）

## 项目结构

```
magekit-explorer/
├── crates/
│   ├── magekit-core/       # 核心类型、配置、事件
│   ├── magekit-fs/         # 文件系统操作
│   ├── magekit-thumbnail/  # 缩略图生成和缓存
│   ├── magekit-search/     # 搜索引擎
│   ├── magekit-plugins/    # 插件系统
│   └── magekit-app/        # 主应用
└── docs/                   # 文档
```

## 开发状态

当前进度：**M3 - 文件操作 + 任务中心 已完成**

- [x] 工作空间结构
- [x] magekit-core 基础实现
- [x] magekit-fs 基础实现
- [x] magekit-thumbnail 基础实现
- [x] GPUI 虚拟列表验证
- [x] 文件系统监听验证
- [x] QuickLook API 验证
- [x] M1: 应用外壳 + 资源管理器 MVP
- [x] M2: 缩略图系统
- [x] M3: 文件操作 + 任务中心
- [ ] M4: 搜索 v1 (rg)
- [ ] M5: 搜索 v2 (Tantivy)
- [ ] M6: 预览面板增强
- [ ] M7: 插件系统准备

查看 [开发计划](docs/DEV_PLAN.md) 了解详细路线图。

## 构建

### 前置要求

- Rust 1.75+
- macOS (当前仅支持 macOS)
- Xcode Command Line Tools

### 编译

```bash
# 检查编译
cargo check

# 构建
cargo build --release

# 运行
cargo run --package magekit-app
```

### 测试

```bash
# 运行所有测试
cargo test

# 运行特定 crate 的测试
cargo test --package magekit-core
```

## 文档

- [产品需求文档](docs/PRODUCT.md)
- [架构设计](docs/ARCHITECTURE.md)
- [开发计划](docs/DEV_PLAN.md)
- [插件系统设计](docs/PLUGINS.md)

## 许可证

MIT License

## 贡献

欢迎贡献！请先阅读开发文档。
