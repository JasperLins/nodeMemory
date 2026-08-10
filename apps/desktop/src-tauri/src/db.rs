//! 数据库初始化与连接管理。
//!
//! 用 `tauri-plugin-sql` v2 管理连接池与 migration：
//! - 在 `lib.rs` 中通过 `build_sql_plugin()` 拿到 plugin 实例并注册
//! - `tauri.conf.json` 的 `plugins.sql.preload` 触发 plugin 启动时连接 DB + 跑 migration
//! - command 通过 `get_sqlite_pool(state)` 取出 `SqlitePool` 引用做查询

use sqlx::SqlitePool;
use tauri::State;
use tauri_plugin_sql::{DbInstances, DbPool, Migration, MigrationKind};

/// 数据库连接字符串（与 `tauri.conf.json` 中 `plugins.sql.preload` 一致）。
/// plugin 会把它解析为 `<app_config_dir>/nodememory.db` 路径。
pub const DB_URL: &str = "sqlite:nodememory.db";

/// 构造 SQL 插件，挂载初始化 migration。
pub fn build_sql_plugin<R: tauri::Runtime>(
) -> tauri::plugin::TauriPlugin<R, Option<tauri_plugin_sql::PluginConfig>> {
    let migrations = vec![Migration {
        version: 1,
        description: "init schema: workspaces/projects/canvases/nodes/edges",
        sql: include_str!("../migrations/0001_init.sql"),
        kind: MigrationKind::Up,
    }];

    tauri_plugin_sql::Builder::default()
        .add_migrations(DB_URL, migrations)
        .build()
}

/// 从 Tauri State 中取出 SQLite 连接池（cheap clone，内部 Arc）。
///
/// 调用方需在 async command 中 `state.0.read().await` 拿读锁。
/// 本函数内部完成锁获取与 variant 匹配，返回 `SqlitePool` clone。
pub async fn get_sqlite_pool(state: &State<'_, DbInstances>) -> Result<SqlitePool, String> {
    let instances = state.0.read().await;
    let db_pool = instances
        .get(DB_URL)
        .ok_or_else(|| format!("database '{}' not loaded yet", DB_URL))?;
    match db_pool {
        DbPool::Sqlite(p) => Ok(p.clone()),
        _ => Err("loaded database is not sqlite".to_string()),
    }
}

/// 生成当前 ISO 8601 UTC 时间戳，如 `2026-08-10T09:00:00Z`。
pub fn now_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// 生成带前缀的 UUID v4（无连字符）ID，如 `proj_xxx` / `node_xxx`。
pub fn new_id(prefix: &str) -> String {
    format!("{}_{}", prefix, uuid::Uuid::new_v4().simple())
}
