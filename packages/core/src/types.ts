/**
 * NodeMemory 领域核心类型
 *
 * 定义依据：demand-prd.md 第 7 章「数据模型设计」
 * 本文件为纯类型定义，不含任何运行时逻辑或平台依赖。
 * 所有上层包（ui / extractor / apps）共享此处类型契约。
 */

// ============================================================================
// 基础别名
// ============================================================================

/** ISO 8601 时间字符串，如 "2026-08-10T09:00:00Z" */
export type ISODateString = string;

/** 实体 ID（字符串型，便于跨端同步合并） */
export type EntityId = string;

/** 二维坐标 */
export interface XYPosition {
  x: number;
  y: number;
}

// ============================================================================
// 节点系统（PRD §4.2, §7）
// ============================================================================

/** 节点类型 —— 对应 PRD F-CV-03 */
export type NodeType =
  | 'text' // 文本
  | 'image' // 图片
  | 'video' // 视频
  | 'audio' // 音频
  | 'document' // 文档
  | 'time' // 时间节点（PRD §4.3）
  | 'group'; // 分组

/** 节点 —— PRD §7.2 Node */
export interface Node {
  id: EntityId;
  projectId: EntityId;
  canvasId: EntityId;
  type: NodeType;
  title: string;
  content: string;
  tags: string[];
  position: XYPosition;
  /** 时间节点专用：日期/周期，其他类型为 null */
  timeInfo: TimeNodeInfo | null;
  createdAt: ISODateString;
  updatedAt: ISODateString;
  deletedAt: ISODateString | null;
}

/** 时间节点信息 —— PRD §4.3 F-TM-01 */
export interface TimeNodeInfo {
  /** ISO 日期，如 "2026-08-10" */
  date: string;
  /** 可选时刻，如 "09:30" */
  time?: string;
  /** 周期类型；非周期为 null */
  cycle: TimeCycle | null;
}

export type TimeCycle = 'daily' | 'weekly' | 'monthly' | 'yearly';

// ============================================================================
// 边 / 关系（PRD §4.2 F-CV-05, §7）
// ============================================================================

/** 边类型：父子 / 关联 / 时序 */
export type EdgeType = 'parent' | 'relate' | 'sequence';

/** 边 —— PRD §7.2 Edge */
export interface Edge {
  id: EntityId;
  sourceNodeId: EntityId;
  targetNodeId: EntityId;
  type: EdgeType;
  metadata: Record<string, unknown>;
}

// ============================================================================
// 源数据（PRD §4.4.2）—— 分层混合提取管线产物
// ============================================================================

export type FileType = 'image' | 'video' | 'audio' | 'document';

/** 提取状态机 —— PRD §4.4.2 status */
export type ExtractStatus =
  | 'pending'
  | 'extracting'
  | 'extracted'
  | 'failed'
  | 'corrected';

/** 源数据 —— PRD §4.4.2（v0.2 扩展） */
export interface SourceData {
  nodeId: EntityId;
  fileType: FileType;
  /** 识别引擎，如 "whisper.cpp" / "tesseract" / "pdf-parse" */
  extractor: string;
  /** 提取所用 Provider 标识 */
  extractProvider: string;
  /** 完整转写/提取文本（按需加载） */
  rawText: string;
  /** 用户校对后的文本；为空则使用 rawText */
  correctedText: string | null;
  /** OCR/ASR 整体置信度 0–1 */
  confidence: number;
  summary: string;
  keywords: string[];
  entities: Record<string, string[]>;
  vector: number[];
  extractedAt: ISODateString;
  status: ExtractStatus;
}

// ============================================================================
// AI 配置（PRD §4.5.1）—— 双轨 Provider
// ============================================================================

/** Provider 角色：提取 / 对话 —— PRD §4.5.1 双轨制 */
export type ProviderRole = 'chat' | 'extract';

/** AI 平台 —— PRD §4.5 */
export type AIProvider =
  | 'openai'
  | 'claude'
  | 'kimi'
  | 'qianwen' // 通义千问
  | 'ollama' // 本地
  | 'custom';

/** AI 配置 —— PRD §7.2 AIConfig（v0.2 扩展，双轨） */
export interface AIConfig {
  id: EntityId;
  provider: AIProvider;
  /** 区分提取/对话双轨 */
  role: ProviderRole;
  /** 加密存储的 API Key（密文） */
  apiKey: string;
  model: string;
  baseUrl: string;
  isDefault: boolean;
  /** Token 预算上限 */
  tokenBudget: number;
}

// ============================================================================
// 对话工作台（PRD §4.6）—— 第二大核心
// ============================================================================

/** 上下文引入粒度 —— PRD §4.6.1 */
export type ContextScope = 'single' | 'multi' | 'flow' | 'project';

/** 对话会话 —— PRD §7.2 Conversation（v0.2 新增） */
export interface Conversation {
  id: EntityId;
  projectId: EntityId;
  title: string;
  pinned: boolean;
  archived: boolean;
  createdAt: ISODateString;
  updatedAt: ISODateString;
}

/** 消息角色 */
export type MessageRole = 'user' | 'assistant';

/** 引用溯源 —— PRD §4.6.2 */
export interface Citation {
  nodeId: EntityId;
  /** 引用片段文本 */
  text: string;
}

/** 消息 —— PRD §7.2 Message（v0.2 新增） */
export interface Message {
  id: EntityId;
  conversationId: EntityId;
  role: MessageRole;
  content: string;
  /** 当前上下文引入的节点 id */
  contextNodeIds: EntityId[];
  /** AI 回答的引用来源 */
  citations: Citation[];
  createdAt: ISODateString;
}

// ============================================================================
// 项目 / 工作区 / 模板（PRD §4.1, §3, §7）
// ============================================================================

/** 项目 —— PRD §7.2 */
export interface Project {
  id: EntityId;
  workspaceId: EntityId;
  name: string;
  icon: string;
  description: string;
  templateId: EntityId | null;
  createdAt: ISODateString;
  updatedAt: ISODateString;
  deletedAt: ISODateString | null;
}

/** 画布 —— PRD §7.1 */
export interface Canvas {
  id: EntityId;
  projectId: EntityId;
  name: string;
  createdAt: ISODateString;
  updatedAt: ISODateString;
}

/** 工作区 —— PRD §7.1 */
export interface Workspace {
  id: EntityId;
  name: string;
  createdAt: ISODateString;
}

/** 默认视图偏好 —— PRD §3.1 */
export type ViewPreference = 'canvas' | 'timeline' | 'relation' | 'tree' | 'cycle';

/** 模板字段定义 —— PRD §3 */
export interface TemplateField {
  key: string;
  label: string;
  type: 'text' | 'number' | 'date' | 'select' | 'tags';
  required?: boolean;
  options?: string[];
}

/** 项目模板 —— PRD §7.2 Template */
export interface Template {
  id: EntityId;
  name: string;
  icon: string;
  fields: TemplateField[];
  /** 建议节点结构描述 */
  nodeStructure: string;
  defaultView: ViewPreference;
  builtIn: boolean;
}

// ============================================================================
// 同步（PRD §4.7）
// ============================================================================

export type SyncStatus = 'idle' | 'syncing' | 'success' | 'conflict' | 'error';

/** 同步日志 —— PRD §7.1 SyncLog */
export interface SyncLog {
  id: EntityId;
  projectId: EntityId;
  status: SyncStatus;
  startedAt: ISODateString;
  finishedAt: ISODateString | null;
  /** 冲突或错误详情 */
  detail: string | null;
}
