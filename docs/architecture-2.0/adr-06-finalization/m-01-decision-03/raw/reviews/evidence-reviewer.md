<!-- SPDX-License-Identifier: MIT -->
# Raw review — evidence-reviewer (independent Session)

| 字段 | 值 |
|---|---|
| Role | `evidence-reviewer` |
| Agent | `reviewer`（pi-subagents） |
| Model / version | `AutoSwitch · Auto`，id `free-switch/auto`，provider `magpie`；harness 未暴露独立 agent version 字段 |
| Run ID | `837a0578-26a8-45f0-a4e0-2dd696de3a48` |
| Mission | `36083618-3402-4cf9-b4e8-cf3d81115856`（2/64 fan-out slots） |
| Independence | fresh Session；仅接收 artifacts 路径，不接收 proposer 推理 |
| Tools available to reviewer | `read` / `ls` / `grep` / `find`（无 shell、无 hash 工具、无 git） |
| Writes performed | none |
| 采集时间 (UTC) | 2027-01-02T11:50Z 前后完成 |

以下为 reviewer 输出（逐条保留结论、引用与发现；仅删除 harness 的 ACP 检索提示行）。

---

## Review — M-01-DECISION-03 evidence package (desktop_macos × clipboard × nspasteboard)

**Identity / independence.** I ran as the `reviewer` subagent (session model metadata: AutoSwitch · Auto, `free-switch/auto`, provider `magpie`). I am independent of the proposer — I had no access to its reasoning or session, only its artifacts. **Tool limitation, stated up front:** this session has only `read`/`ls`/`grep`/`find` — no shell, exec, or hashing tool. **No files were written or modified.** Two things were therefore impossible by construction: recomputing any SHA-256, and running any git command.

### Q1 — Consumer path: proven, or inferred from type names?

**Verdict: PROVEN as a static chain; NOT proven end-to-end at runtime. `DesktopPlatform` is genuinely ruled out at the real drive call sites — but two of the four citations used to argue that are false.**

Verified chain, each link read directly:
- `Request::ClipboardGet` / `ClipboardSet(String)` — `crates/app/floom-app/src/drive/server.rs:46,54`; wire parsing `:95,98`.
- `pub fn serve<R: Presenter, P: Platform>` → `let mut driver = Driver::new(runner, platform, window);` — `drive/server.rs:161,167`.
- Dispatch → `driver.clipboard_get()` / `driver.clipboard_set(text)` — `drive/server.rs:225,229`.
- `pub struct Driver<'a, R, P: Platform> { platform: &'a mut P }` — `drive.rs:114`; `clipboard_get` — `drive.rs:340`; `clipboard_set` — `drive.rs:345`.
- Trait — `crates/platform/floom-platform/src/lib.rs:128`; `Platform::clipboard` defaults to `None` (`:118-132`).
- `fn clipboard(&mut self) -> Option<&mut dyn Clipboard> { Some(self) }` — `winit_backend.rs:831`; `impl Clipboard for WinitPlatform` — `:891`; `set_text` — `:906-909`; `get_text` — `:900-901`.
- `system_read_text() { read_text(&NSPasteboard::generalPasteboard()) }` — `clipboard.rs:43-44`; `system_write_text` → `generalPasteboard(); clearContents(); write_text(…)` — `:49-53`.

Concrete `P` at the only real drive call sites is `WinitPlatform`, by signature, not inference:
- `crates/app/floom/src/lib.rs:557` `fn answer_driver(&mut self, platform: &mut WinitPlatform)` → `:563` `server::answer(…)`.
- `crates/app/floom/src/platform.rs:490-492` same signature → `:502` `server::answer(…)`.

`DesktopPlatform` (in-process `String`: `crates/platform/floom-platform-desktop/src/lib.rs:373-382`) never reaches `server::answer`: a repo-wide grep for `answer_driver` hits only `crates/app/floom/src/lib.rs:{557,838,930}`, `crates/app/floom/src/platform.rs:{421,490}`, plus `platform.rs:1488` (a separate `answer_drive<P>` for the mobile/ohos cfg arms). So the exclusion holds.

**However:** both of the extra call sites the evidence cites are wrong — `crates/ecosystem/floom-editor/examples/ide/src/main.rs:123` and `examples/floom-macos/src/main.rs:82` contain **no** `answer_driver` / `server::answer` (grep returned no matches; `examples/floom-macos/src/main.rs` has no drive wiring at all). See Finding P1-3.

**And the load-bearing gap:** nowhere does any evidence execute a `clipboard set` / `clipboard get` *request* against a real platform. The only drive-level clipboard tests assert the **no-clipboard** branch: `drive.rs:275-276` `assert_eq!(driver.clipboard_get(), None); assert!(!driver.clipboard_set("ignored"));`, and `drive_server.rs:228-232` only tests `Request::parse`. The D-02 runtime evidence calls `platform.set_text(CLIPBOARD_PROBE)` directly in the example — `examples/floom-macos/src/main.rs:139` — i.e. it covers the *tail* of the chain but not the drive→`Driver`→`Clipboard` seam. Tail proven at runtime, middle proven statically, join never executed.

Also note: `get_text` falls back to the in-process `String` (`winit_backend.rs:900-901`), so **a same-process read-back cannot distinguish NSPasteboard from `DesktopPlatform`**; only D-02's cross-process read does that work.

### Q2 — SHA-256 recomputation

**Verdict: NOT RECOMPUTABLE IN THIS SESSION (no shell/exec tool); and the hash is UNANCHORED.**

- Draft cites `42307f30…a3b924aa` twice: `draft-record.md:28` (column 14) and `:35` (TSV row). Format is valid: 64 chars, lowercase hex.
- A repo-wide literal grep for that digest returns **only those two lines in `draft-record.md`**. It appears nowhere in `raw/verification-results.json`, nowhere in `raw/baseline.json`, nowhere in any log. So even a reviewer with a shell would be checking one hand-written claim against one file.
- **Log hashes do not exist to recompute.** Grep for `sha256` across `m-01-decision-03/raw/` yields only: `baseline.json:24` (the matrix's own hash), `baseline.json:48` (the `cited_source_sha256` map), and `general_sha256_before/after=51f127…` (the *pasteboard content* hash) at `verification-results.json:59`. `raw_logs` is a bare path list — `verification-results.json:65` — with no digests.
- Internal consistency *does* hold where checkable: `baseline.json` claims the matrix is `bytes: 193, lines: 1, data_rows: 0`; the matrix file contains exactly one header line and no data rows. `baseline.json` head `ad6eeb33…` = `verification-results.json` `baseline_head`, matching `draft-record.md`'s stated baseline.
- The `CHAIN-UNCHANGED-SINCE-D02` check is a **git claim I cannot verify** in this session. It is the single link that transfers D-02's runtime result onto the current HEAD.

### Q3 — Headless test: did the round-trip assertion run?

**Verdict: NO. Honest status = SKIPPED / NOT VERIFIED. The package records this honestly; the draft's TSV `reason` does not.**

- `raw/logs/cargo-clipboard-test.log`: `running 2 tests`; `an_empty_pasteboard_reads_as_no_text … ok`; `text_round_trips_through_the_pasteboard … floom-platform-desktop: this process has no pasteboard daemon (write=true, changeCount=0), skipping the round trip; the general pasteboard is covered by scripts/manual/macos-smoke.sh` → `ok`; `EXIT=0`.
- The `ok` is produced by an early `return`: `clipboard.rs:315` `if !wrote || pasteboard.changeCount() == 0 { eprintln!(… skipping the round trip …); return; }` — the assertions at `clipboard.rs:~322-330` never executed.
- `tests/lifecycle.rs::desktop_clipboard_and_ime … ok` asserts only capability *bits* (`lifecycle.rs:14-19`), not clipboard behavior — it cannot upgrade this result.
- The package is honest: `verification-results.json` records `"result": "SKIPPED_NOT_VERIFIED"`. The same honesty is **not** carried into the draft's row (Finding P1-1).

### Q4 — Named-pasteboard probe: product path or isolation feasibility?

**Verdict: ISOLATION FEASIBILITY ONLY. The general pasteboard was provably untouched this round — which is exactly why it is not product evidence.**

- The probe writes `NSPasteboard(name: NSPasteboard.Name(rawValue: name))` — `logs/pbprobe3.swift.txt:19-22` — while the product hardcodes `NSPasteboard::generalPasteboard()` at `clipboard.rs:44` and `:50`. No env hook, feature, or parameter diverts the product path.
- General pasteboard untouched, verified in the writer log: `general_changeCount_before=476 after=476`, `PASS general_changeCount_unchanged`, `general_sha256_before=51f1271e… after=51f1271e…`, `PASS general_content_unchanged` — `logs/pbprobe3-writer.log:5-10`.
- Cross-process read is real and consistent: both reader logs `changeCount=1 value=floom-m01d03-nonce-93cbfe8bfbdbd85e68c1bf651e485765 … READER_VERDICT=pass`.
- Useful side-fact: the probe begins `_ = NSApplication.shared` (`pbprobe3.swift.txt:12`) and then the named pasteboard works. That demonstrates the headless skip is a **test-harness limitation** (no main-thread `NSApplication` in a libtest binary), not a platform limitation — i.e. this coverage is convertible into a real automated test.

### Q5 — Does the total evidence support `implementation = Present`?

**Verdict: `Partial` for this round's package as submitted. `Present` is reachable, but not on the evidence presented here.**

What is solid: the implementation exists and is the real thing — `WinitPlatform::set_text` unconditionally calls `system_write_text` → `NSPasteboard::generalPasteboard()`; D-02 recorded a genuine out-of-process read-back (`m-01-decision-02/raw/verification-results.json`: `GUI-CLIPBOARD-ROUNDTRIP` PASS, `matched=true`, `actual_assertion_executed: true`; `CROSS-PROCESS-READ` `CROSS_PROCESS_ASSERT=pass`; `PASTEBOARD-CHANGECOUNT` 377→378). That is not type-name inference.

What blocks `Present` *for this record*:
1. This round executed **no** product-path run (`PRODUCT-PATH-ISOLATED-GUI: NOT_EXECUTED`) and the only test that could have — the headless one — **SKIPPED**.
2. The transfer of D-02's result onto HEAD `ad6eeb33` rests entirely on `CHAIN-UNCHANGED-SINCE-D02`, a git claim no hash in the package anchors.
3. The drive→`Clipboard` join is never executed by anyone.
4. `evidence_reference` is an **untracked** file — schema §5 allows only tracked `repo:`/`git:` paths and §92 requires path existence + hash match **before** a revision is accepted.
5. `provider` is unregistered, and `identity-registry-proposal.md:103` says a record with no registry entry is *rejected*.

None of this is "Unknown" — the evidence is substantial and points one way. But `Present` as a certification-matrix state must be auditable from the referenced evidence file, and today it is not.

### Q6 — Should certification remain `Pending`? Any basis for `Supported`?

**Yes, `Pending` is correct. There is no basis for `Supported` whatsoever.** Schema rejects `Supported` with `Partial`; evidence resolution has not succeeded; no registered provider ID; `raw/reviews/` was empty at read time; C-03 condition 4 unmet.

### Q7 — Failed / unverified / assumption items that must not be hidden

1. Headless round trip **SKIPPED**, assertions never ran (`clipboard.rs:315`).
2. Product-path GUI verification **NOT EXECUTED** this round (no isolated session/VM).
3. Named-pasteboard probe = **isolation feasibility only**; a named pasteboard is left behind in the pasteboard server, an undocumented side effect.
4. `CHAIN-UNCHANGED-SINCE-D02` — **unverified assumption** in the reviewer's session.
5. `evidence_sha256` — **format-valid, value unverified** by the reviewer.
6. `evidence_reference` **untracked**; violates schema §5.
7. Provider `nspasteboard` **unregistered**.
8. Reviewer is `pending_owner_assignment`; `raw/reviews/` empty — no independent review existed before this document.
9. Drive `clipboard set/get` **never executed end-to-end**; drive tests only cover the `None`-clipboard branch.
10. Two cited drive call sites are **false** (P1-3).
11. "Skipped ⇒ covered by `scripts/manual/macos-smoke.sh`" is an assumption: that script's only clipboard assertion is `matched=true` (`macos-smoke.sh:39`), the same same-process comparison that cannot distinguish NSPasteboard from the in-process `String`.
12. Scope is one machine/one OS: macOS 26.7 (25G229) arm64, M4 Pro.
13. D-02 side effect U-06 carried forward: the general clipboard was overwritten and never restored.

### Findings

- **P0-1 — the draft row is not acceptable as a matrix row.** `evidence_reference` points at an untracked file and `evidence_sha256` cannot be resolved against any tracked blob. `draft-record.md:26,28`; schema `:76,80,92`.
- **P1-1 — `reason` overstates what this round did.** `draft-record.md:33,35` implies an executed round trip. Smallest fix: `read-only path trace; headless round trip skipped; predecessor GUI evidence, chain-diff unverified`.
- **P1-2 — no end-to-end drive clipboard execution exists anywhere.** One GUI run answering a real `clipboard set`/`clipboard get` over the drive port is the missing coverage.
- **P1-3 — two of the four drive call-site citations are false.** The conclusion survives on `floom/src/lib.rs:557,563` and `floom/src/platform.rs:490-502` alone.
- **P1-4 — `CHAIN-UNCHANGED-SINCE-D02` is unverified in the reviewer session and carries the whole upgrade.**
- **P2-1 — orphan nonce artifact.** `raw/logs/nonce.txt` contains a nonce that appears nowhere else in `raw/`.
- **P2-2 — `raw_logs` paths are relative to the wrong directory for the file that contains them.**
- **P2-3 — `Capability::CLIPBOARD` is claimed by an adapter that is an in-process `String`.** Pre-existing, not caused by this draft, but a matrix row reading `desktop_macos × clipboard = Present` inherits the ambiguity.
- **P2-4 — schema v1 has no operational definition of `Present` vs `Partial`.** Owner-level gap.

**Merge verdict: OK with notes — do not accept the row yet.**

**Overall recommendation: `Partial`** for the package as submitted. `Present` becomes defensible after three cheap actions: (a) verify the chain diff and record it verbatim; (b) track the evidence directory and re-anchor `evidence_reference`/`evidence_sha256`; (c) correct `reason`.

---

Skipped / not checked: SHA-256 recomputation (no shell or hashing tool in this session); all git assertions. Risk: `implementation = Present` rests on a git diff the reviewer could not execute.
