/**
 * NodeMemory 接口契约（DTO + Input）
 *
 * 定义依据：demand-prd.md 第 7 章数据模型 + 第 4 章功能需求
 * 用途：前端 invoke ↔ Rust command 的输入输出类型契约
 *
 * 依赖方向铁律（DEVELOPMENT.md §3.2）：本文件不依赖任何上层。
 * 所有 DTO 字段与 packages/core/src/types.ts 中的领域类型对齐（camelCase）。
 *
 * R6 Rust 实现 src-tauri/src/models.rs 时，必须用 #[serde(rename_all = "camelCase")]
 * 保证字段名与本文件一致；前端 invoke 拿到的 JSON 可直接 as 对应 DTO 使用。
 */

import type {
  Canvas,
  Edge,
  EdgeType,
  EntityId,
  ISODateString,
  Node,
  NodeType,
  Project,
  TimeNodeInfo,
  XYPosition,
} from './types';

// ============================================================================
// DTO（Data Transfer Object）—— 与领域类型同名同结构
// 显式导出，方便前端 invoke 后类型断言；Rust 端序列化必须严格对齐
// ============================================================================

/** 项目 DTO —— 与 types.ts Project 完全一致 */
export type ProjectDto = Project;

/** 画布 DTO */
export type CanvasDto = Canvas;

/** 节点 DTO —— 与 types.ts Node 完全一致（tags/timeInfo 已是结构化对象） */
export type NodeDto = Node;

/** 边 DTO */
export type EdgeDto = Edge;

// ============================================================================
// 输入类型（create_xxx / update_xxx command 参数）
// ============================================================================

/** F-PM-01 创建项目输入 */
export interface CreateProjectInput {
  name: string;
  icon?: string;
  description?: string;
  templateId?: EntityId;
  /** 工作区 id；v0.1 仅一个默认工作区，可不传，Rust 端默认 ws_default */
  workspaceId?: EntityId;
}

/** F-PM-02 软删除项目输入（id 直接作为参数，无需 struct，保留此类型用于一致性） */
export interface SoftDeleteProjectInput {
  id: EntityId;
}

/** F-CV-02 创建节点输入 */
export interface CreateNodeInput {
  projectId: EntityId;
  canvasId: EntityId;
  type: NodeType;
  title?: string;
  content?: string;
  tags?: string[];
  position: XYPosition;
  /** 时间节点专用；其他类型为 undefined（Rust 端存 NULL） */
  timeInfo?: TimeNodeInfo;
}

/**
 * F-CV-04 更新节点 patch
 *
 * 字段语义：
 * - 字段缺失（undefined）= 不修改
 * - 字段为 null（仅 timeInfo 支持）= 显式清空
 *
 * tags/position 字段：undefined = 不改；提供值 = 替换为该值
 * timeInfo：undefined = 不改；null = 清空；提供对象 = 替换
 */
export interface UpdateNodePatch {
  title?: string;
  content?: string;
  tags?: string[];
  position?: XYPosition;
  timeInfo?: TimeNodeInfo | null;
}

/** F-CV-05 创建边输入 */
export interface CreateEdgeInput {
  sourceNodeId: EntityId;
  targetNodeId: EntityId;
  type: EdgeType;
  metadata?: Record<string, unknown>;
}

// ============================================================================
// 工具类型（前端调用 invoke 时辅助）
// ============================================================================

/** 所有 invoke command 名称（前端桥接层用 keyof 校验） */
export const COMMAND_NAMES = {
  listProjects: 'list_projects',
  createProject: 'create_project',
  getProject: 'get_project',
  softDeleteProject: 'soft_delete_project',
  listNodes: 'list_nodes',
  createNode: 'create_node',
  updateNode: 'update_node',
  deleteNode: 'delete_node',
  listEdges: 'list_edges',
  createEdge: 'create_edge',
  deleteEdge: 'delete_edge',
  /** 健康检查（脚手架阶段保留） */
  ping: 'ping',
} as const;

export type CommandName = (typeof COMMAND_NAMES)[keyof typeof COMMAND_NAMES];

/** invoke 错误统一类型（Rust 端 Result<T, String> 的 String 错误） */
export type InvokeError = string;

/** 时间戳工具：生成 ISO 8601 UTC（与 Rust chrono 对齐） */
export function nowISO(): ISODateString {
  return new Date().toISOString();
}

/** 生成实体 id（前端临时占位用；最终由 Rust 端 uuid v4 生成并返回） */
export function tempEntityId(prefix: 'proj' | 'canvas' | 'node' | 'edge'): EntityId {
  return `${prefix}_${Math.random().toString(36).slice(2, 10)}_${Date.now().toString(36)}`;
}
