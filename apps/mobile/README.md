# apps/mobile —— Tauri 移动端（占位）

> 状态：**占位**（v0.5+ 启用）。当前无 Android/iOS 原生工程。

## 为什么现在只有占位

移动端原生工程（`gen/android`、`gen/ios`）需通过 `tauri android init` / `tauri ios init` 生成，依赖：
- Android：Android Studio + NDK + 4 个 rustup target（见 DEVELOPMENT.md §4.4）
- iOS：Xcode + CocoaPods + 3 个 rustup target（仅 macOS）

这些 SDK 未安装时初始化会失败，故本目录暂留占位说明。

## 启用方式（v0.5+）

```bash
# 1. 安装移动端依赖（见 DEVELOPMENT.md §4.4）
# 2. 在仓库根初始化（会复用 apps/desktop/src-tauri 的 lib.rs）
pnpm tauri android init
pnpm tauri ios init        # 仅 macOS

# 3. 运行
pnpm tauri android dev
pnpm tauri ios dev
```

## 复用策略

移动端**复用**桌面端的核心：
- 前端：同一套 React + `@nodememory/ui`（响应式适配，PRD §6.6）
- Rust：`apps/desktop/src-tauri/src/lib.rs` 的 `#[cfg_attr(mobile, ...)]` 入口

差异点（用条件编译或平台插件区分）：
- OCR：移动用系统 Vision/ML Kit，桌面用 Tesseract/PaddleOCR（PRD §4.4.4）
- ASR：移动用系统 Speech，桌面用 whisper.cpp
- 高精度任务：移动端标记"待桌面端增强"（PRD §4.4.4）
