<!-- SPDX-License-Identifier: MIT -->
# M-01-DECISION-02 — Provider Candidate Approval

**Approved candidate identity:** `desktop_macos` × `clipboard` × `nspasteboard`

**Status: CANDIDATE IDENTITY APPROVED.** 这不是 Provider 正式注册；未创建认证记录或矩阵条目。

## 批准内容

- Provider ID 候选为 `nspasteboard`（小写、显式命名，来源为实现责任而不是包名或诊断字符串推断；
  规则见 `docs/architecture-2.0/adr-06-finalization/identity-registry-proposal.md:49-81`）。
- Platform 身份为 `desktop_macos`：compile-target macOS 的显式平台身份；不得使用裸 `desktop`
  聚合身份（`or-05/raw/source-mapping.json:112-171` 中 `bare_desktop` 为 NOT_APPROVED_AGGREGATE）。
- Capability 身份为 `clipboard`：`Capability::CLIPBOARD = 1 << 1`，值为 `0x0002`
  （`crates/platform/floom-platform/src/capabilities.rs:67`）。

## 实现与调用链证据

- 系统剪贴板读写：`crates/platform/floom-platform-desktop/src/clipboard.rs:43`（system read）、`:49`
  （system write）、`:56` / `:62`（Clipboard trait read/write）、`:70`（string type）。
- `WinitPlatform::clipboard()` 返回 `Some(self)`：`crates/platform/floom-platform-desktop/src/winit_backend.rs:831-833`。
- 消费路径：`crates/app/floom-app/src/drive.rs:340`（clipboard_get）、`:345`（clipboard_set），
  经 `drive/server.rs:225-229` 调用 `Platform::clipboard()`（详见 `consumer-alignment.md`）。
- 本轮 GUI 验证：见 `initial-record-verification.md` 与 `raw/verification-results.json`。

## 未授权事项

- `or-05/raw/source-mapping.json` 的 `provider_ids.real_ids_approved` 仍为 `[]`。
- 未注册 Provider，未创建 `docs/architecture-2.0/certification/certification-matrix.tsv`，未创建
  `CertificationRecord`，未声明 `Supported`。
- Provider Implementation Owner 角色仍为 `PENDING_OWNER_ASSIGNMENT`。
