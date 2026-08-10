/**
 * App —— 桌面应用根组件
 *
 * 骨架阶段实现 PRD §6.3 三栏布局：
 *   左工具栏(64px) | 中央 Canvas 画布 | 右对话工作台(360px)
 * 当前为占位，后续由 R5 前端工程师填充真实交互。
 */
import { useMemo, useState } from 'react';
import {
  CanvasView,
  type NodeCardData,
} from '@nodememory/ui';
import type { Node, Edge } from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import './styles.css';

export default function App() {
  // 骨架：一个示例节点，证明画布可用
  const [nodes] = useState<Node<NodeCardData>[]>([
    {
      id: 'demo-1',
      type: 'nmNode',
      position: { x: 240, y: 120 },
      data: { title: '欢迎使用 NodeMemory', type: 'text', tags: ['demo'] },
    },
  ]);
  const [edges] = useState<Edge[]>([]);

  const header = useMemo(
    () => (
      <header className="nm-header">
        <span className="nm-logo">● NodeMemory</span>
        <span className="nm-breadcrumb">未命名项目</span>
        <span className="nm-spacer" />
        <span className="nm-status">脚手架就绪 · v0.1</span>
      </header>
    ),
    [],
  );

  return (
    <div className="nm-app">
      {header}
      <div className="nm-body">
        <aside className="nm-toolbar" aria-label="工具栏">
          {/* 工具栏图标占位 —— PRD §6.3 */}
          <button title="选择">▣</button>
          <button title="添加节点 (N)">＋</button>
          <button title="连线 (L)">↔</button>
          <button title="时间节点">◷</button>
          <button title="搜索 (Ctrl+K)">⌕</button>
        </aside>
        <main className="nm-canvas">
          <CanvasView nodes={nodes} edges={edges} />
        </main>
        <aside className="nm-panel" aria-label="对话工作台">
          <div className="nm-panel-title">AI 对话工作台</div>
          <div className="nm-panel-placeholder">
            <p>右侧主面板常驻对话（PRD §4.6）。</p>
            <p className="nm-muted">脚手架阶段：占位</p>
          </div>
        </aside>
      </div>
      <footer className="nm-footer">
        <span>节点 1</span>
        <span className="nm-spacer" />
        <span>缩放 100%</span>
        <span>Token 0 / 8000</span>
      </footer>
    </div>
  );
}
