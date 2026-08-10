/**
 * 提取引擎类型 —— PRD §4.4 分层混合提取管线
 *
 * 设计原则（见 demand-prd.md §4.4.1）：
 *  - 识别与理解解耦：OCR/ASR/文档解析在本地输出纯文本，LLM 只处理文本
 *  - 提取 Provider 与对话 Provider 分离（双轨）
 *  - 诚实承诺：文档类 100% 准确；OCR/ASR 可追溯可校对
 */
import type { FileType } from '@nodememory/core';

// ============================================================================
// 段一：识别（本地确定性，输出纯文本）—— PRD §8.3 段一
// ============================================================================

/** 识别结果 —— 本地引擎输出 */
export interface RecognitionResult {
  /** 提取的纯文本 */
  text: string;
  /** 整体置信度 0–1；文档解析为 1.0 */
  confidence: number;
  /** 识别引擎名 */
  engine: string;
  /** 元数据（EXIF / 媒体信息 / 页数等） */
  meta: Record<string, unknown>;
}

/** 文档解析器接口（PDF/Word/TXT/Excel）—— 准确率 100% */
export interface DocumentParser {
  readonly name: string;
  /** 支持的文件类型 */
  supports(fileType: FileType, mimeType: string): boolean;
  /** 解析为纯文本 */
  parse(input: ParserInput): Promise<RecognitionResult>;
}

/** OCR 引擎接口（图片） */
export interface OCREngine {
  readonly name: string;
  supports(fileType: FileType, mimeType: string): boolean;
  recognize(input: RecognitionInput): Promise<RecognitionResult>;
}

/** ASR 引擎接口（音频/视频转写） */
export interface ASREngine {
  readonly name: string;
  supports(fileType: FileType, mimeType: string): boolean;
  transcribe(input: RecognitionInput): Promise<RecognitionResult>;
}

/** 统一输入：文件字节流 */
export interface RecognitionInput {
  /** 原始字节 */
  data: Uint8Array;
  mimeType: string;
  fileName: string;
}

/** 文档解析输入（同 RecognitionInput，语义独立） */
export type ParserInput = RecognitionInput;

// ============================================================================
// 段二：理解（LLM 生成摘要/关键词/向量）—— PRD §8.3 段二
// ============================================================================

/** 提取 Provider 统一接口 —— PRD §4.5.1 chat/embed */
export interface ExtractProvider {
  readonly id: string;
  /** 由文本生成结构化源数据 */
  generateSummary(input: SummaryInput): Promise<SummaryOutput>;
  /** 生成向量嵌入 */
  embed(text: string): Promise<number[]>;
}

export interface SummaryInput {
  text: string;
  fileType: FileType;
  /** 最大摘要长度（控制 token） */
  maxTokens?: number;
}

export interface SummaryOutput {
  summary: string;
  keywords: string[];
  entities: Record<string, string[]>;
}

// ============================================================================
// 管线编排 —— PRD §4.4.1 分层混合管线
// ============================================================================

/** 管线输入 */
export interface ExtractionRequest {
  data: Uint8Array;
  mimeType: string;
  fileName: string;
  fileType: FileType;
}

/** 管线输出 —— 写入 SourceData */
export interface ExtractionResult {
  rawText: string;
  confidence: number;
  extractor: string;
  extractProvider: string;
  summary: string;
  keywords: string[];
  entities: Record<string, string[]>;
  vector: number[];
}

/**
 * 提取管线接口 —— 协调「识别 → 理解」两段。
 * 实现由平台层注入（桌面：本地引擎；移动：系统 API 兜底）。
 */
export interface ExtractionPipeline {
  /** 执行完整提取 */
  extract(request: ExtractionRequest): Promise<ExtractionResult>;
}
