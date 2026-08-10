/**
 * Canvas 组件 —— PRD §4.2 画布与节点系统
 *
 * 基于 React Flow（@xyflow/react），封装领域节点类型。
 * 这是 ui 包的核心导出，apps/desktop 直接消费。
 *
 * 当前为骨架占位（脚手架阶段）：
 *  - 渲染一个可平移/缩放的空画布
 *  - 暴露 NodeCard 自定义节点（PRD §6.4 卡片式节点）
 *  - 类型与 @nodememory/core 对齐
 *
 * 后续由 R5 前端工程师填充 F-CV-02~10（创建/连线/框选/撤销等）。
 */
import { memo } from 'react';
import { Handle, Position, type Node, type NodeProps } from '@xyflow/react';
import type { NodeType } from '@nodememory/core';

/** 本组件对应的 React Flow 节点类型 */
type NmNode = Node<NodeCardData>;

/** 画布自定义节点数据 —— 承载领域 Node 的可编辑字段
 *  注：React Flow 要求 Node 泛型 data 满足 Record<string, unknown>，
 *  故保留索引签名（unknown 类成员保证类型安全）。
 */
export interface NodeCardData {
  title: string;
  type: NodeType;
  tags: string[];
  /** PRD §6.4 状态徽标（如"需校对"） */
  badge?: string;
  [key: string]: unknown;
}

/** 节点卡片 —— PRD §6.4：卡片式，圆角，悬停高亮，选中品牌色描边 */
function NodeCardComponent({ data }: NodeProps<NmNode>) {
  return (
    <div
      className="nm-node-card"
      style={{
        minWidth: 200,
        minHeight: 80,
        borderRadius: 10,
        background: 'var(--nm-panel-bg, #171A21)',
        border: '1px solid var(--nm-border, #262B36)',
        padding: 12,
        color: 'var(--nm-text, #E6E8EE)',
        fontSize: 14,
      }}
    >
      <Handle type="target" position={Position.Top} />
      <div style={{ fontWeight: 600 }}>{data.title || '未命名节点'}</div>
      {data.tags.length > 0 && (
        <div style={{ marginTop: 6, fontSize: 12, opacity: 0.7 }}>
          {data.tags.join(' · ')}
        </div>
      )}
      {data.badge && (
        <div
          style={{
            marginTop: 6,
            display: 'inline-block',
            fontSize: 11,
            padding: '2px 6px',
            borderRadius: 4,
            background: 'var(--nm-warn, #F5B73A)',
            color: '#000',
          }}
        >
          {data.badge}
        </div>
      )}
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
}

export const NodeCard = memo(NodeCardComponent);
NodeCard.displayName = 'NodeCard';
