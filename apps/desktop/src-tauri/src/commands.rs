//! Tauri command 实现 —— 项目 / 节点 / 边的 CRUD。
//!
//! 命名约定：snake_case（前端 invoke 时 camelCase 参数自动映射）。
//! 错误处理：`Result<T, String>`，把底层错误转字符串返回前端（v0.1 简化）。

use tauri::State;
use tauri_plugin_sql::DbInstances;

use crate::db::{get_sqlite_pool, new_id, now_iso};
use crate::models::{
    CreateEdgeInput, CreateNodeInput, CreateProjectInput, EdgeDto, NodeDto, ProjectDto,
    UpdateNodePatch,
};

// ============================================================================
// 项目
// ============================================================================

#[tauri::command]
pub async fn list_projects(state: State<'_, DbInstances>) -> Result<Vec<ProjectDto>, String> {
    let pool = get_sqlite_pool(&state).await?;
    let rows = sqlx::query(
        "SELECT id, workspace_id, name, icon, description, template_id, created_at, updated_at, deleted_at \
         FROM projects WHERE deleted_at IS NULL ORDER BY created_at DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.iter().map(ProjectDto::from_row).collect())
}

#[tauri::command]
pub async fn create_project(
    state: State<'_, DbInstances>,
    input: CreateProjectInput,
) -> Result<ProjectDto, String> {
    let pool = get_sqlite_pool(&state).await?;
    let id = new_id("proj");
    let now = now_iso();
    let icon = input.icon.unwrap_or_else(|| "📁".to_string());
    let description = input.description.unwrap_or_default();
    let template_id = input.template_id;

    sqlx::query(
        "INSERT INTO projects (id, workspace_id, name, icon, description, template_id, created_at, updated_at, deleted_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL)",
    )
    .bind(&id)
    .bind("ws_default")
    .bind(&input.name)
    .bind(&icon)
    .bind(&description)
    .bind(&template_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    // 为新项目创建默认画布「主画布」
    let canvas_id = new_id("canvas");
    sqlx::query(
        "INSERT INTO canvases (id, project_id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
    )
    .bind(&canvas_id)
    .bind(&id)
    .bind("主画布")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    // 回读
    let row = sqlx::query(
        "SELECT id, workspace_id, name, icon, description, template_id, created_at, updated_at, deleted_at \
         FROM projects WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(ProjectDto::from_row(&row))
}

#[tauri::command]
pub async fn get_project(
    state: State<'_, DbInstances>,
    id: String,
) -> Result<Option<ProjectDto>, String> {
    let pool = get_sqlite_pool(&state).await?;
    let row = sqlx::query(
        "SELECT id, workspace_id, name, icon, description, template_id, created_at, updated_at, deleted_at \
         FROM projects WHERE id = ?1 AND deleted_at IS NULL",
    )
    .bind(&id)
    .fetch_optional(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(row.as_ref().map(ProjectDto::from_row))
}

#[tauri::command]
pub async fn soft_delete_project(
    state: State<'_, DbInstances>,
    id: String,
) -> Result<(), String> {
    let pool = get_sqlite_pool(&state).await?;
    let now = now_iso();
    sqlx::query("UPDATE projects SET deleted_at = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&now)
        .bind(&now)
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ============================================================================
// 画布（v0.1 辅助：前端需要拿 canvas_id 才能调 list_nodes/create_node）
// ============================================================================

#[tauri::command]
pub async fn list_canvases(
    state: State<'_, DbInstances>,
    project_id: String,
) -> Result<Vec<crate::models::CanvasDto>, String> {
    let pool = get_sqlite_pool(&state).await?;
    let rows = sqlx::query(
        "SELECT id, project_id, name, created_at, updated_at FROM canvases WHERE project_id = ?1 ORDER BY created_at ASC",
    )
    .bind(&project_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.iter().map(crate::models::CanvasDto::from_row).collect())
}

// ============================================================================
// 节点
// ============================================================================

#[tauri::command]
pub async fn list_nodes(
    state: State<'_, DbInstances>,
    canvas_id: String,
) -> Result<Vec<NodeDto>, String> {
    let pool = get_sqlite_pool(&state).await?;
    let rows = sqlx::query(
        "SELECT id, project_id, canvas_id, type, title, content, tags, position_x, position_y, time_info, created_at, updated_at, deleted_at \
         FROM nodes WHERE canvas_id = ?1 AND deleted_at IS NULL ORDER BY created_at ASC",
    )
    .bind(&canvas_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.iter().map(NodeDto::from_row).collect())
}

#[tauri::command]
pub async fn create_node(
    state: State<'_, DbInstances>,
    input: CreateNodeInput,
) -> Result<NodeDto, String> {
    let pool = get_sqlite_pool(&state).await?;
    let id = new_id("node");
    let now = now_iso();
    let title = input.title.unwrap_or_default();
    let content = input.content.unwrap_or_default();
    let tags_json = serde_json::to_string(&input.tags.unwrap_or_default())
        .map_err(|e| e.to_string())?;
    let time_info_json = match &input.time_info {
        Some(info) => Some(serde_json::to_string(info).map_err(|e| e.to_string())?),
        None => None,
    };

    sqlx::query(
        "INSERT INTO nodes (id, project_id, canvas_id, type, title, content, tags, position_x, position_y, time_info, created_at, updated_at, deleted_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, NULL)",
    )
    .bind(&id)
    .bind(&input.project_id)
    .bind(&input.canvas_id)
    .bind(input.r#type.as_db_str())
    .bind(&title)
    .bind(&content)
    .bind(&tags_json)
    .bind(input.position.x)
    .bind(input.position.y)
    .bind(&time_info_json)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let row = sqlx::query(
        "SELECT id, project_id, canvas_id, type, title, content, tags, position_x, position_y, time_info, created_at, updated_at, deleted_at \
         FROM nodes WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(NodeDto::from_row(&row))
}

#[tauri::command]
pub async fn update_node(
    state: State<'_, DbInstances>,
    id: String,
    patch: UpdateNodePatch,
) -> Result<NodeDto, String> {
    let pool = get_sqlite_pool(&state).await?;

    let mut sets: Vec<&'static str> = Vec::new();
    let mut params: Vec<Option<String>> = Vec::new();

    if let Some(title) = patch.title {
        sets.push("title = ?");
        params.push(Some(title));
    }
    if let Some(content) = patch.content {
        sets.push("content = ?");
        params.push(Some(content));
    }
    if let Some(tags) = patch.tags {
        let tags_json = serde_json::to_string(&tags).map_err(|e| e.to_string())?;
        sets.push("tags = ?");
        params.push(Some(tags_json));
    }
    match patch.time_info {
        None => {}
        Some(None) => {
            sets.push("time_info = ?");
            params.push(None);
        }
        Some(Some(info)) => {
            let json = serde_json::to_string(&info).map_err(|e| e.to_string())?;
            sets.push("time_info = ?");
            params.push(Some(json));
        }
    }
    if let Some(pos) = patch.position {
        // SQLite REAL 列对 TEXT 字面量有亲和性转换，String bind 安全。
        sets.push("position_x = ?");
        params.push(Some(pos.x.to_string()));
        sets.push("position_y = ?");
        params.push(Some(pos.y.to_string()));
    }

    if sets.is_empty() {
        // 没有字段要更新：直接回读
        let row = sqlx::query(
            "SELECT id, project_id, canvas_id, type, title, content, tags, position_x, position_y, time_info, created_at, updated_at, deleted_at \
             FROM nodes WHERE id = ?1",
        )
        .bind(&id)
        .fetch_one(&pool)
        .await
        .map_err(|e| e.to_string())?;
        return Ok(NodeDto::from_row(&row));
    }

    // 总是更新 updated_at
    let now = now_iso();
    sets.push("updated_at = ?");
    params.push(Some(now));

    let sql = format!("UPDATE nodes SET {} WHERE id = ?", sets.join(", "));
    let mut query = sqlx::query(&sql);
    for p in &params {
        query = query.bind(p.clone());
    }
    query = query.bind(&id);
    query.execute(&pool).await.map_err(|e| e.to_string())?;

    let row = sqlx::query(
        "SELECT id, project_id, canvas_id, type, title, content, tags, position_x, position_y, time_info, created_at, updated_at, deleted_at \
         FROM nodes WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(NodeDto::from_row(&row))
}

#[tauri::command]
pub async fn delete_node(
    state: State<'_, DbInstances>,
    id: String,
) -> Result<(), String> {
    let pool = get_sqlite_pool(&state).await?;
    let now = now_iso();
    sqlx::query("UPDATE nodes SET deleted_at = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&now)
        .bind(&now)
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ============================================================================
// 边
// ============================================================================

#[tauri::command]
pub async fn list_edges(
    state: State<'_, DbInstances>,
    canvas_id: String,
) -> Result<Vec<EdgeDto>, String> {
    let pool = get_sqlite_pool(&state).await?;
    let rows = sqlx::query(
        "SELECT e.id, e.source_node_id, e.target_node_id, e.type, e.metadata, e.created_at \
         FROM edges e JOIN nodes n ON e.source_node_id = n.id \
         WHERE n.canvas_id = ?1 ORDER BY e.created_at ASC",
    )
    .bind(&canvas_id)
    .fetch_all(&pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.iter().map(EdgeDto::from_row).collect())
}

#[tauri::command]
pub async fn create_edge(
    state: State<'_, DbInstances>,
    input: CreateEdgeInput,
) -> Result<EdgeDto, String> {
    let pool = get_sqlite_pool(&state).await?;
    let id = new_id("edge");
    let now = now_iso();
    let metadata = input
        .metadata
        .unwrap_or_else(|| serde_json::json!({}));
    let metadata_json = serde_json::to_string(&metadata).map_err(|e| e.to_string())?;

    sqlx::query(
        "INSERT INTO edges (id, source_node_id, target_node_id, type, metadata, created_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&id)
    .bind(&input.source_node_id)
    .bind(&input.target_node_id)
    .bind(input.r#type.as_db_str())
    .bind(&metadata_json)
    .bind(&now)
    .execute(&pool)
    .await
    .map_err(|e| e.to_string())?;

    let row = sqlx::query(
        "SELECT id, source_node_id, target_node_id, type, metadata, created_at FROM edges WHERE id = ?1",
    )
    .bind(&id)
    .fetch_one(&pool)
    .await
    .map_err(|e| e.to_string())?;

    Ok(EdgeDto::from_row(&row))
}

#[tauri::command]
pub async fn delete_edge(
    state: State<'_, DbInstances>,
    id: String,
) -> Result<(), String> {
    let pool = get_sqlite_pool(&state).await?;
    sqlx::query("DELETE FROM edges WHERE id = ?1")
        .bind(&id)
        .execute(&pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}
