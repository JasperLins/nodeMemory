//! DTO 与输入类型 —— 与 `packages/core/src/types.ts` 严格对齐。
//!
//! 序列化约定：
//! - 所有 struct 用 `#[serde(rename_all = "camelCase")]`，让 Rust snake_case → JS camelCase
//! - DB 列名为 snake_case，与 Rust 字段名一致；从 `SqliteRow` 手动构造 DTO
//! - `tags` 在 DB 是 JSON 字符串，DTO 用 `Vec<String>`
//! - `position` 拆为 DB 的 `position_x` / `position_y`，DTO 用 `XYPosition { x, y }`
//! - `time_info` 在 DB 是 JSON 字符串或 NULL，DTO 用 `Option<TimeNodeInfo>`
//! - `metadata` 在 DB 是 JSON 字符串，DTO 用 `serde_json::Value`

use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqliteRow;
use sqlx::Row;

// ============================================================================
// 基础类型
// ============================================================================

/// 二维坐标 —— 对应 types.ts XYPosition
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct XYPosition {
    pub x: f64,
    pub y: f64,
}

/// 节点类型 —— 对应 types.ts NodeType
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeType {
    Text,
    Image,
    Video,
    Audio,
    Document,
    Time,
    Group,
}

impl NodeType {
    pub fn as_db_str(&self) -> &'static str {
        match self {
            NodeType::Text => "text",
            NodeType::Image => "image",
            NodeType::Video => "video",
            NodeType::Audio => "audio",
            NodeType::Document => "document",
            NodeType::Time => "time",
            NodeType::Group => "group",
        }
    }
}

/// 边类型 —— 对应 types.ts EdgeType
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeType {
    Parent,
    Relate,
    Sequence,
}

impl EdgeType {
    pub fn as_db_str(&self) -> &'static str {
        match self {
            EdgeType::Parent => "parent",
            EdgeType::Relate => "relate",
            EdgeType::Sequence => "sequence",
        }
    }
}

/// 周期类型 —— 对应 types.ts TimeCycle
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeCycle {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// 时间节点信息 —— 对应 types.ts TimeNodeInfo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeNodeInfo {
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    pub cycle: Option<TimeCycle>,
}

// ============================================================================
// DTO（前端 invoke 返回值，camelCase 字段）
// ============================================================================

/// 项目 DTO —— 对应 types.ts Project
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
    pub template_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl ProjectDto {
    pub fn from_row(row: &SqliteRow) -> Self {
        Self {
            id: row.try_get("id").unwrap_or_default(),
            workspace_id: row.try_get("workspace_id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            icon: row.try_get("icon").unwrap_or_else(|_| "📁".to_string()),
            description: row.try_get("description").unwrap_or_default(),
            template_id: row.try_get("template_id").ok().flatten(),
            created_at: row.try_get("created_at").unwrap_or_default(),
            updated_at: row.try_get("updated_at").unwrap_or_default(),
            deleted_at: row.try_get("deleted_at").ok().flatten(),
        }
    }
}

/// 画布 DTO —— 对应 types.ts Canvas
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CanvasDto {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
}

impl CanvasDto {
    pub fn from_row(row: &SqliteRow) -> Self {
        Self {
            id: row.try_get("id").unwrap_or_default(),
            project_id: row.try_get("project_id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_else(|_| "主画布".to_string()),
            created_at: row.try_get("created_at").unwrap_or_default(),
            updated_at: row.try_get("updated_at").unwrap_or_default(),
        }
    }
}

/// 节点 DTO —— 对应 types.ts Node
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeDto {
    pub id: String,
    pub project_id: String,
    pub canvas_id: String,
    #[serde(rename = "type")]
    pub r#type: NodeType,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub position: XYPosition,
    pub time_info: Option<TimeNodeInfo>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

impl NodeDto {
    pub fn from_row(row: &SqliteRow) -> Self {
        let tags_json: String = row.try_get("tags").unwrap_or_else(|_| "[]".to_string());
        let tags: Vec<String> =
            serde_json::from_str(&tags_json).unwrap_or_default();

        let px: f64 = row.try_get("position_x").unwrap_or(0.0);
        let py: f64 = row.try_get("position_y").unwrap_or(0.0);

        let time_info_str: Option<String> = row.try_get("time_info").ok().flatten();
        let time_info = time_info_str
            .as_deref()
            .and_then(|s| serde_json::from_str::<TimeNodeInfo>(s).ok());

        let type_str: String = row.try_get("type").unwrap_or_else(|_| "text".to_string());
        let r#type = match type_str.as_str() {
            "text" => NodeType::Text,
            "image" => NodeType::Image,
            "video" => NodeType::Video,
            "audio" => NodeType::Audio,
            "document" => NodeType::Document,
            "time" => NodeType::Time,
            "group" => NodeType::Group,
            _ => NodeType::Text,
        };

        Self {
            id: row.try_get("id").unwrap_or_default(),
            project_id: row.try_get("project_id").unwrap_or_default(),
            canvas_id: row.try_get("canvas_id").unwrap_or_default(),
            r#type,
            title: row.try_get("title").unwrap_or_default(),
            content: row.try_get("content").unwrap_or_default(),
            tags,
            position: XYPosition { x: px, y: py },
            time_info,
            created_at: row.try_get("created_at").unwrap_or_default(),
            updated_at: row.try_get("updated_at").unwrap_or_default(),
            deleted_at: row.try_get("deleted_at").ok().flatten(),
        }
    }
}

/// 边 DTO —— 对应 types.ts Edge
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeDto {
    pub id: String,
    pub source_node_id: String,
    pub target_node_id: String,
    #[serde(rename = "type")]
    pub r#type: EdgeType,
    pub metadata: serde_json::Value,
}

impl EdgeDto {
    pub fn from_row(row: &SqliteRow) -> Self {
        let metadata_str: String = row.try_get("metadata").unwrap_or_else(|_| "{}".to_string());
        let metadata: serde_json::Value =
            serde_json::from_str(&metadata_str).unwrap_or(serde_json::json!({}));

        let type_str: String = row.try_get("type").unwrap_or_else(|_| "relate".to_string());
        let r#type = match type_str.as_str() {
            "parent" => EdgeType::Parent,
            "relate" => EdgeType::Relate,
            "sequence" => EdgeType::Sequence,
            _ => EdgeType::Relate,
        };

        Self {
            id: row.try_get("id").unwrap_or_default(),
            source_node_id: row.try_get("source_node_id").unwrap_or_default(),
            target_node_id: row.try_get("target_node_id").unwrap_or_default(),
            r#type,
            metadata,
        }
    }
}

// ============================================================================
// 输入类型（前端 invoke 参数）
// ============================================================================

/// 创建项目入参
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub template_id: Option<String>,
}

/// 创建节点入参
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNodeInput {
    pub project_id: String,
    pub canvas_id: String,
    #[serde(rename = "type")]
    pub r#type: NodeType,
    pub title: Option<String>,
    pub content: Option<String>,
    pub tags: Option<Vec<String>>,
    pub position: XYPosition,
    pub time_info: Option<TimeNodeInfo>,
}

/// 更新节点补丁
///
/// `time_info` 三态：
/// - `None` → 不改
/// - `Some(None)` → 清空
/// - `Some(Some(info))` → 设置新值
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNodePatch {
    pub title: Option<String>,
    pub content: Option<String>,
    pub tags: Option<Vec<String>>,
    pub position: Option<XYPosition>,
    pub time_info: Option<Option<TimeNodeInfo>>,
}

/// 创建边入参
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEdgeInput {
    pub source_node_id: String,
    pub target_node_id: String,
    #[serde(rename = "type")]
    pub r#type: EdgeType,
    pub metadata: Option<serde_json::Value>,
}
