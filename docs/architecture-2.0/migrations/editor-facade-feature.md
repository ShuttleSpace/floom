# Editor facade Feature 迁移说明

Owner Decision Date: 2026-12-30
Decision Status: APPROVED
详见：[`ADR-09 Post-Approval Owner Clarification`](../adr/ADR-09-runtime-default-dependency-closure-feature-boundary.md#post-approval-owner-clarification--editor-runtime-dependency-boundary)。

## 旧行为

默认配置下可以直接使用 `floom::editor`，并且默认引入 `floom-editor` 依赖闭包。

## 新行为

默认配置不再包含 `floom-editor`。`floom::editor` 不再在默认 Feature 下暴露。

`floom-editor` crate、全部公共 API 和类型定义保持不变。

## 需要继续使用 facade Editor API 的消费者

在自己的 `floom` 依赖配置中显式启用：

```toml
features = ["editor"]
```

启用后恢复原有 `floom::editor` facade 入口、模块路径、函数签名和类型路径。

## 直接使用 floom-editor 的消费者

独立 crate `floom-editor` 仍然保留，原有 API 不因本次 facade Feature 调整而删除。现有 Editor examples 与 `floom-showcase` 继续直接依赖 `floom-editor` crate。

## Editor 与 TSX 的组合

Editor 与 TSX Feature 相互独立；可分别启用 `editor`、`tsx` 或同时启用 `editor,tsx`，不会互相意外启用。

## 兼容性说明

本次变更明确标识为 **Default-access breaking change**：旧消费者若不启用 `editor` Feature，将无法再默认访问 `floom::editor`。

本说明不宣称完全无破坏兼容，也不决定发布版本号或 SemVer 发布策略。
