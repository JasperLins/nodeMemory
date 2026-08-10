/**
 * @nodememory/extractor —— 提取引擎抽象 barrel
 *
 * 仅定义接口契约，实现在平台层（apps/desktop 的 Rust 侧）注入。
 * 依赖方向：extractor → core（单向）。
 */

export * from './types';
