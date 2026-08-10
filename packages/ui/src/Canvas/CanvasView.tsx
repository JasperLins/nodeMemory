/**
 * CanvasView —— 无限画布容器
 *
 * 封装 React Flow，集成 MiniMap / Background / Controls（PRD §6.3 中央画布）。
 * 骨架阶段：暴露受控的 nodes/edges 与变更回调，apps 层注入状态管理。
 */
import { useCallback, type FC } from 'react';
import {
  ReactFlow,
  MiniMap,
  Background,
  Controls,
  BackgroundVariant,
  applyNodeChanges,
  applyEdgeChanges,
  addEdge,
  type Node,
  type NodeTypes,
  type Edge,
  type NodeChange,
  type EdgeChange,
  type Connection,
  type OnNodesChange,
  type OnEdgesChange,
  type OnConnect,
} from '@xyflow/react';
import { NodeCard, type NodeCardData } from './NodeCard';

export interface CanvasViewProps {
  nodes: Node<NodeCardData>[];
  edges: Edge[];
  onNodesChange?: (nodes: Node<NodeCardData>[]) => void;
  onEdgesChange?: (edges: Edge[]) => void;
  onConnect?: (edges: Edge[]) => void;
}

// nodeTypes 注册表：React Flow 的 NodeTypes 索引签名要求通用 Node，
// 此处我们的 NodeCard 绑定到 Node<NodeCardData>，用 NodeTypes 类型标注并通过断言收敛。
const nodeTypes: NodeTypes = { nmNode: NodeCard };

export const CanvasView: FC<CanvasViewProps> = ({
  nodes,
  edges,
  onNodesChange,
  onEdgesChange,
  onConnect,
}) => {
  const handleNodesChange = useCallback<OnNodesChange>(
    (changes: NodeChange[]) => {
      if (onNodesChange) {
        const next = applyNodeChanges(changes, nodes) as unknown as Node<NodeCardData>[];
        onNodesChange(next);
      }
    },
    [nodes, onNodesChange],
  );

  const handleEdgesChange = useCallback<OnEdgesChange>(
    (changes: EdgeChange[]) => {
      if (onEdgesChange) {
        const next = applyEdgeChanges(changes, edges) as unknown as Edge[];
        onEdgesChange(next);
      }
    },
    [edges, onEdgesChange],
  );

  const handleConnect = useCallback<OnConnect>(
    (connection: Connection) => {
      if (onConnect) {
        const next = addEdge(connection, edges) as unknown as Edge[];
        onConnect(next);
      }
    },
    [edges, onConnect],
  );

  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      onNodesChange={handleNodesChange}
      onEdgesChange={handleEdgesChange}
      onConnect={handleConnect}
      fitView
      style={{ background: 'var(--nm-canvas-bg, #0E0F13)' }}
    >
      <Background variant={BackgroundVariant.Dots} gap={20} size={1} />
      <MiniMap
        pannable
        zoomable
        style={{ background: 'var(--nm-panel-bg, #171A21)' }}
      />
      <Controls />
    </ReactFlow>
  );
};

CanvasView.displayName = 'CanvasView';
