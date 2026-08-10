//! NodeMemory 桌面应用 —— Rust 后端入口（库）。
//!
//! 这里定义 Tauri command（供前端 invoke），并装配插件。
//! v0.1：项目管理 + 画布节点系统（4 表 + 默认 workspace，普通 SQLite）。

mod commands;
mod db;
mod models;

/// 健康检查 command —— 前端可用 `invoke('ping')` 验证桥通。
#[tauri::command]
fn ping() -> &'static str {
    "pong"
}

/// 应用初始化：注册 command 与插件。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(db::build_sql_plugin())
        .invoke_handler(tauri::generate_handler![
            ping,
            // 项目
            commands::list_projects,
            commands::create_project,
            commands::get_project,
            commands::soft_delete_project,
            // 画布（v0.1 辅助：前端拿 canvas_id 用）
            commands::list_canvases,
            // 节点
            commands::list_nodes,
            commands::create_node,
            commands::update_node,
            commands::delete_node,
            // 边
            commands::list_edges,
            commands::create_edge,
            commands::delete_edge,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
