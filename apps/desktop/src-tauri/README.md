# src-tauri —— NodeMemory 桌面 Rust 后端

> Tauri 2.0 应用壳。前端在 `apps/desktop`，此处是 Rust 后端。

## 结构

```
src-tauri/
├─ Cargo.toml              # Rust 依赖与 release 优化
├─ build.rs                # Tauri 构建脚本
├─ tauri.conf.json         # Tauri 配置（窗口/打包/插件）
├─ capabilities/
│  └─ default.json         # 权限集（cap-based security）
└─ src/
   ├─ main.rs              # 二进制入口（桌面）
   └─ lib.rs               # 库入口（command + 插件装配，桌面+移动共用）
```

## 开发

```bash
# 在仓库根
pnpm tauri dev      # 启动桌面应用（带热重载）
pnpm tauri build    # 打包安装包
```

> Tauri CLI 会自动执行 `beforeDevCommand`（`pnpm dev`）拉起 Vite。

## 当前能力（脚手架阶段）

- `ping` command —— 前端 `invoke('ping')` 返回 `"pong"`，验证前后端桥通
- `tauri-plugin-opener` —— 打开外部链接（示例插件）

## 后续填充（R6 Rust 工程师）

| 功能 | 依赖 | 对应 PRD |
|------|------|---------|
| 本地加密存储 | tauri-plugin-sql + SQLCipher | §4.7 |
| 文件读写 | tauri-plugin-fs | §4.4 |
| whisper.cpp 调用 | sidecar / Rust FFI | §4.4.1 |
| Tesseract OCR 调用 | sidecar / Rust binding | §4.4.1 |
| AI Provider HTTP 调用 | reqwest | §4.5 |
| 多端同步 | 自研 / WebDAV | §4.7 |

## 图标

`tauri.conf.json` 的 `bundle.icon` 暂为空数组。准备正式打包前，用 Tauri CLI 生成：
```bash
pnpm tauri icon path/to/source-icon.png
```
生成后把 `bundle.icon` 改回标准图标列表。

## 跨端说明

`lib.rs` 用 `#[cfg_attr(mobile, tauri::mobile_entry_point)]` 标注，使同一份库可被移动端复用。移动端工程（`apps/mobile`）通过 `tauri android init` / `tauri ios init` 引用本 crate。
