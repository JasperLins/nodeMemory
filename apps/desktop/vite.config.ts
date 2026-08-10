import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// Tauri 2.0 推荐 Vite 配置
// 文档：https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [react()],
  // Tauri 期望前端构建到 dist/，并通过固定端口 dev
  // 防止 Vite 监听 src-tauri 后端文件
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // 忽略 Rust 后端变更，避免无谓重载
      ignored: ['**/src-tauri/**'],
    },
  },
  // Tauri 用环境变量覆盖产物目录
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    target: 'es2022',
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_DEBUG,
  },
});
