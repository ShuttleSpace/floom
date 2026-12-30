# TSX facade Feature 迁移说明

Owner Decision Date: 2026-12-30
Decision Status: APPROVED
详见：[`ADR-09 Post-Approval Owner Clarification`](../adr/ADR-09-runtime-default-dependency-closure-feature-boundary.md#post-approval-owner-clarification--tsx-runtime-dependency-boundary)。

## 旧行为

默认配置下可以直接使用 `floom::tsx`。

## 新行为

默认配置不再包含 `floom-tsx`，也不默认引入 SWC 依赖闭包。`floom::tsx` 不再在默认 Feature 下暴露。

## 需要继续使用 facade TSX API 的消费者

在自己的 `floom` 依赖配置中显式启用：

```toml
features = ["tsx"]
```

启用后恢复原有 `floom::tsx` facade 入口、模块路径、函数签名和类型路径。

## 直接使用 floom-tsx 的消费者

独立 crate `floom-tsx` 仍然保留，原有 API 不因本次 facade Feature 调整而删除。

## 构建期生成项目

CLI 生成项目继续通过 build-dependencies 使用 `floom-tsx` 和 `floom-dsl`；现有 TSX build-time generator 工作流保持不变。

## 兼容性说明

本次变更明确标识为 **Default-access breaking change**：旧消费者若不启用 `tsx` Feature，将无法再默认访问 `floom::tsx`。

本说明不宣称完全无破坏兼容，也不决定发布版本号或 SemVer 发布策略。
