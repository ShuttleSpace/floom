# ADR-05 — Security / DevTools / Agent Permission Boundary

| 项 | 值 |
|---|---|
| ADR | ADR-05（Approved） |
| ADR Status | **APPROVED** |
| Owner Review Status | **APPROVED** |
| Owner Approval Date | 2026-12-30 |
| 日期 | 2026-12-30 |
| 授权依据 | Owner 2026-12-30 裁定 OD-10：仅授权 ADR-05 Draft 编写；其后 Owner 于 2026-12-30 对提交 `1b87363b` 正式批准 ADR-05；PoC 与产品实现均未授权 |
| 关联合同条款 | AC-8、AC-12（关联 AC-2 的诚实声明约束、AC-5 的信任边界但不决定插件隔离） |
| 关联 Phase 2 项 | GAP-12、GAP-17（关联 GAP-07）；P-05、P-07；OD-07 |
| 关联 Phase 1 项 | `SEC-01`、`APP-01`、`DEV-02`、`CLI-01`（`SEC-01` 为 Needs ADR/PoC） |
| 关闭记录 | [`owner-closure.md`](../phase-2-reconciliation/owner-closure.md) |

> 本文件已于 2026-12-30 由 Owner 正式批准（APPROVED）；审批依据为 Owner 对提交 `1b87363b` 的 ADR-05 最终审阅裁定。ADR-05 获得正式批准不构成 PoC 授权、技术实现授权或产品实现授权；PoC Authorization: NOT GRANTED；Product Implementation Authorization: NOT GRANTED。不得将任何选项或未选定事项视为已选方案。

## Context / Problem

Floom 1.x 已有多个本地开发/自动化入口，且部分入口可以驱动运行中的应用或向 Agent 暴露工具：

- `crates/app/floom-app/src/drive/server.rs`：loopback TCP 驱动服务（`enum Request`、`serve`、loopback bind），有 `tests/drive.rs`、`drive_server.rs` 等测试源码。
- `crates/devtools/floom-devtools/src/transport.rs`：loopback-only bind、每会话 token、origin 检查；提供 inspector/树/样式/布局/性能等开发工具传输。
- `crates/system/floom-accuracy/src/agent/{protocol,transport}.rs`：版本化 agent 协议与 loopback/dev token 传输。
- `crates/app/floom-mcp/src/lib.rs`：MCP 适配器，把 tool call 映射到 Tap/TypeText 等 `Command`；它本身不启动 app，但能命令已运行 app。
- `crates/app/floom-cli/src/main.rs`：提供 `verify`、`run`、`package`、`drive` 等机器可读验证与操作入口。

现有安全基线是本地 loopback 与基础 token/origin 守卫，这是可保留的资产；但 Phase 1/2 只读审计未找到跨入口的权限（permission）、范围（scope）、显式审批（approval）、审计（audit log）和生产构建禁用（production disable）实现，也未找到移动/Web 设备认证闭环。MCP/Agent 可以发起写入或命令类动作，仅靠 loopback token 不能构成完整授权模型。若在缺少边界定义的情况下扩展远程调试或高权限写入/命令执行，会把本地开发能力暴露为高风险接口。

因此需要先形成统一的安全边界 ADR：明确威胁模型、受保护资产、受控动作、跨入口契约、审批与审计要求、生产禁用边界及 PoC 证据门槛；不在本 ADR 中选择具体认证协议、权限框架或 token 格式。

## Frozen Contract References

依据 `docs/architecture-2.0/architecture-contract-draft.md`（Frozen v1；冻结记录 [`architecture-contract-freeze.md`](../architecture-contract-freeze.md)，契约 SHA-256 `a73de27b41ef2584310aa9a79c1392d2574411cf8ff6d0eb3549e373571d9bfa`）：

- **AC-8**（DevTools 跨平台与安全契约）：
  1. 先稳定统一协议和桌面端实现与验证；
  2. 再按设备认证逐步扩展到移动与 Web，不以所有平台功能立即完全一致作为前置条件；
  3. 远程访问必须始终具备认证、权限边界和生产禁用边界；
  4. 本地/远程调试协议、身份模型、权限粒度、审计和生产禁用机制的具体实现待安全 PoC 与 ADR；不得从本条自行发明默认端口、令牌流程或权限列表。
- **AC-12**（AI-first 权限与审计边界）：
  1. 为 Agent 与工具提供可机器读取的项目模型、诊断与验证工具；
  2. 写入与执行受权限、范围、审批及审计约束；
  3. 不能以“仅能读取”或“所有操作均需人工确认”的二选一替代权限/范围/审批/审计；
  4. 具体角色权限、审批节点、审计格式与自动化边界待安全 PoC 与 ADR。
- **AC-2 第 4 条**（诚实声明）：任何 `Supported/Implemented` 声明必须有真实实现与验收证据；本 ADR 不对任何安全能力作已实现声明。
- **AC-5 第 3–4 条**（边界提示）：静态链接不是沙箱，隔离需要真实安全边界证据；插件隔离与信任分级属 ADR-04/插件范围，本 ADR 只定义共享安全边界并与其保持兼容，不越权决定插件隔离技术。

> 约束：Q1–Q239 保持 `Unknown`，Q240–Q253 保持 `E1`；本 ADR 不补写或提升任何决策证据等级。

## Phase 1 / Phase 2 Evidence

### Phase 1 证据

- [`implementation-evidence.md`](../phase-1-audit/implementation-evidence.md) AC-8：已存在 drive、devtools、agent、MCP 的本地协议/传输资产，但“移动/Web 真实设备认证、统一传输语义、远端认证/权限/审批/审计/生产禁用均缺”。AC-12：机器接口、MCP、`floom verify` 与 agent benchmark 是已有资产；全仓未找到 permission/scope/approval/audit 枚举或执行门，也未找到生产构建强制禁用 devtools/agent/drive 的编译期或配置开关。
- [`keep-refactor-replace-remove-ledger.md`](../phase-1-audit/keep-refactor-replace-remove-ledger.md)：
  - `SEC-01`：统一 DevTools/Agent/Drive/MCP 协议的认证、权限、范围、审批、审计与生产禁用；`Needs ADR/PoC`；现有 loopback/token/origin 为应保留基线，但不能当完整授权。
  - `APP-01`（`floom-app`/drive/host）与 `DEV-02`（`floom-devtools`/transport/inspector）`Keep`；`CLI-01` `Keep`。
  - 证据指向 `crates/app/floom-app/src/drive/server.rs:31,161,279-288`、`crates/devtools/floom-devtools/src/transport.rs:2,90-146,447`、`crates/app/floom-mcp/src/lib.rs:84-168`。
- [`dependency-audit.md`](../phase-1-audit/dependency-audit.md)：未提供额外安全协议实现；本 ADR 不把依赖存在当作安全边界证据。

> 历史文档一致性说明：Phase 1 `implementation-evidence.md` AC-12 结尾写作 `ADR-12`，而 Phase 1 ledger `SEC-01` 与 Phase 2 问题清单均为 `ADR-05`；本 Draft 依据 Owner 授权使用 `ADR-05`。按 Owner 要求，Phase 1 历史文件保持不变，不在本 ADR 中修改该差异。

### Phase 2 证据与 Owner 裁定

- [`gap-register.md`](../phase-2-reconciliation/gap-register.md)：
  - **GAP-12**（AC-8）：统一协议未收敛；移动/Web 设备认证、远端认证、权限边界、生产禁用无实现；`Missing` + `Transitional gap`（桌面先行合法）。
  - **GAP-17**（AC-12）：机器接口存在，但写/执行缺权限、范围、审批、审计与生产构建禁用；loopback token/origin 不是完整权限模型；`Missing` + `Partial`。
  - 关联 **GAP-07**（插件信任/审批边界，`Missing` + `Transitional gap`），与 ADR-05 共享威胁面但由插件 ADR/PoC 处理隔离执行域。
- [`adjustment-proposals.md`](../phase-2-reconciliation/adjustment-proposals.md)：P-05（信任/权限/审批/审计执行边界）与 P-07（统一 DevTools/Agent/Drive/MCP 契约与安全边界）；二者保留现有本地工具与 loopback token/origin 基线。
- [`adr-poc-and-owner-decisions.md`](../phase-2-reconciliation/adr-poc-and-owner-decisions.md)：`ADR-05` 关联 `SEC-01`、`APP-01`、`DEV-02`、`PLG-03`；建议 PoC 为 `PoC-SEC-01`（未来需单独授权）。
- **Owner OD-07（APPROVED，2026-12-30）**：风险分级、权限控制、显式审批和审计方向；远程调试需要认证与权限控制；生产默认禁用远程调试；高风险写入/命令执行不得仅凭 loopback token 放行；桌面优先，移动/Web 分阶段；不预选权限框架、认证协议或 token 格式。
- **Owner OD-10（APPROVED，2026-12-30）**：仅授权本 Draft；不授权 PoC、不授权产品实现、不修改源码/测试/Cargo/CI/构建脚本。

### 证据边界

以上均为静态源码/测试源码与文档对账，不是运行验证；未运行任何测试或设备验证。`Test` 仅表示测试源码存在及断言意图，不表示已通过。未发现权限/审批/审计/生产禁用的结论，不据此推断实现不存在于未检查区域，而是标记为现有证据范围内 `Missing`。

## Goals / Non-goals

### Goals

1. 定义覆盖所有本地/设备/远程入口（至少 Drive、DevTools、Agent、MCP，以及 CLI/工具链的写入/执行路径）的共享安全边界要求与不变量。
2. 建立威胁模型：明确受保护资产、信任主体/边界、攻击面、受控动作与失陷后果。
3. 定义权限、范围、显式审批、审计（含审计失败行为）、高风险执行行为与生产禁用的语义要求与可验证证据门槛，不选择具体实现技术。
4. 保留现有本地 loopback token/origin 基线与本地开发体验，定义其向后兼容边界及何时需要更强控制。
5. 为 `PoC-SEC-01` 提供待验证问题、正反例和退出条件；为后续实现授权提供可审计依据。

### Non-goals

- 不选择认证协议、token 格式、权限框架、策略语言、角色模型、加密算法或审计存储技术。
- 不实现任何源码、协议端点、权限检查、UI、日志或生产构建开关；不修改产品/测试/Cargo/CI。
- 不决定默认端口、默认开关、具体权限清单或权限粒度数值。
- 不开放远程调试、不实现移动/Web 设备认证、不宣称任何能力已 `Supported/Implemented`。
- 不决定插件隔离技术、插件 IDL 或插件信任分级细节（属 ADR-04/后续范围）；不与静态链接即沙箱的说法混同。
- 不改变 Architecture Contract v1、Phase 1 历史证据或 Phase 2 已关闭基线。

## Constraints and Invariants

1. **合同优先**：AC-8/AC-12 是边界依据；具体机制保持待 ADR/PoC，不能由本 ADR 自行发明。
2. **远程访问生产禁用边界**：远程访问必须始终同时具备认证、权限边界和生产禁用边界，三者缺一不可。生产构建与默认配置必须默认禁用全部远程访问入口，不仅限于远程调试，还包括远程 Drive/DevTools/Agent/MCP、跨设备/网络入口以及经网络触发的写入/命令执行；任何启用都必须显式、受认证/权限/审计约束，且不得通过隐藏状态、回退路径或默认开关绕过。具体开关形态、默认端口、构建实现与是否允许生产显式启用待 PoC/Owner 决定，不在本 ADR 预选。
3. **高风险动作不因 loopback 放行**：高风险写入/命令执行不得仅凭 loopback token 放行；必须有权限/范围/审批/审计边界。
4. **桌面优先、分平台认证**：桌面端先稳定；移动/Web 通过设备认证分阶段扩展，不以所有平台一致性作前置。
5. **保留现有基线**：现有 loopback-only、per-session token、origin 检查是受保护资产；后续方案必须证明不退化，且不得以“统一”为由删除基线保护。
6. **全入口一致性**：权限/范围/审批/审计语义必须在 Drive、DevTools、Agent、MCP 与相关 CLI/工具写入路径上保持一致；不能存在未覆盖的绕过入口。
7. **可机器读取与可验证**：保留机器可读项目模型/诊断/`verify` 能力；写入和执行边界必须能被测试/证据验证，不能只写在文档中。
8. **诚实声明**：在 PoC/实现证据前，不得宣称权限、审计、生产禁用或统一协议已完成；不得把 loopback token 当完整权限模型。
9. **二选一禁止**：不能以“只能读取”或“所有动作都人工确认”替代权限/范围/审批/审计的组合；具体自动化边界待 PoC/Owner。
10. **不预选技术**：本 ADR 的选项只用于比较结构性取舍；具体协议/框架/格式均显式延迟。
11. **授权边界**：本阶段只产出 Draft（含修订稿）；任何 PoC 与实现须单独 Owner 授权。
12. **审计失败与高风险执行失败关闭**：当审计无法可靠记录（写入失败、不可用、完整性异常等）时，高风险写入/命令执行必须拒绝或停止，不得静默执行或把未审计结果当作成功；审批缺失/拒绝/过期、范围不符、执行中断/超时/部分失败/重试或重放等行为必须可观测、可追溯并失败关闭。具体失败分类、生命周期细节与机制待 PoC/Owner 决定。

## Options and Trade-offs

> 以下为结构性选项比较，均未被选中；可由 PoC 评估后由 Owner 决定，且不得从本表推断默认方案。

### 选项维度 1：跨入口安全边界的组织方式

- **A. 共享策略/执行边界**：Drive/DevTools/Agent/MCP 共享一套策略判定与审计语义，各入口通过统一边界执行。
  - 优点：一致性高、避免入口漂移、单点审计与负例验证。
  - 代价：前期耦合/迁移较大，需要处理各入口现状与协议差异；实现细节待 PoC。
- **B. 每个入口各自执行 + 共享契约**：各入口保留现有传输/适配器，按同一语义契约各自实现权限/审批/审计。
  - 优点：渐进、保留现有工具与 loopback 行为，适合桌面优先。
  - 代价：容易出现语义漂移、遗漏入口或不同入口证据不一致；需要强契约测试与矩阵校验。
- **C. 独立安全边界层/网关**：在现有入口与执行动作之间增加一层受控边界/代理。
  - 优点：可集中控制写入/执行风险与审计。
  - 代价：新增组件与信任边界，需要证明不可绕过、低延迟与跨平台可行性；具体形态待 PoC。

### 选项维度 2：风险策略与审批模型

- **A. 按动作风险分级 + 范围授权 + 高风险显式审批**：只读诊断、普通写入、高风险写入/命令执行分级处理，审批与审计按级别应用。
  - 优点：符合 OD-07 方向，保留自动化效率并约束高风险动作。
  - 代价：分类边界、误报/审批疲劳、角色与范围定义待 PoC。
- **B. 以显式动作白名单/范围为主**：未在授权范围内动作默认拒绝，审批用于越界/高风险。
  - 优点：默认拒绝清晰、易审计。
  - 代价：白名单维护成本高，可能影响本地开发体验，范围粒度待证。
- **C. 开发/生产双模式边界**：开发模式允许受控调试但保留审计与基本保护；生产模式默认禁用远程调试与写入/执行入口。
  - 优点：直接体现 OD-07 的生产默认禁用方向。
  - 代价：模式切换、误配置与构建边界验证需单独证明，不能替代细粒度权限。

> **维度 2 的可组合性**：A（按动作风险分级 + 范围授权 + 显式审批）、B（显式动作白名单/默认拒绝）与 C（开发/生产双模式边界）不是互斥三选一，也不是必须同时采用。A 与 B 可在同一策略中组合（例如风险分级与显式范围/默认拒绝叠加）；C 属于环境/构建禁用边界维度，可与 A、B 任一或两者组合，但不能替代细粒度权限、范围、审批和审计。组合方式、优先级、冲突处理及是否组合由 PoC 评估并交 Owner 决定；本 ADR 不预选组合。

### 选项维度 3：协议统一节奏

- **A. 先统一语义契约，传输/协议逐步收敛**：保留现有入口适配器，先定义跨入口共享安全模型与证据。
  - 优点：与 AC-8 桌面优先、分阶段扩展一致，降低一次性迁移风险。
  - 代价：过渡期需防漂移和多入口测试矩阵。
- **B. 同步收敛统一协议与安全模型**：先收敛统一协议/入口，再开放扩展。
  - 优点：长期一致性强。
  - 代价：迁移范围与兼容风险更大，可能阻塞已有本地工作流。

**待 Owner/PoC 决定的不是“选哪个技术”，而是先验证哪些结构边界能满足 AC-8/AC-12 与 OD-07。**

## Risks

1. **权限/审批范围过宽或过窄**：过宽会削弱安全边界；过窄导致本地开发不可用或审批疲劳。需要风险分级与正反例证据。
2. **入口绕过**：Drive/DevTools/Agent/MCP/CLI 任一入口未纳入会形成绕过；需要跨入口一致性与负例测试。
3. **loopback token 被视为完整授权**：与 Owner 决定冲突；需要明确高风险动作不得仅凭 token 放行的负例。
4. **生产误暴露**：生产构建若未默认禁用全部远程访问入口（包括只禁用远程调试却漏掉远程 Drive/DevTools/Agent/MCP 等入口），将造成高风险暴露；需要构建/运行负例证据。
5. **审计过度收集或泄露**：审计内容可能包含敏感信息或成为攻击面；需要最小化、完整性与访问边界评估。
6. **协议迁移破坏本地开发**：统一过程可能破坏现有 loopback/token/origin 工作流；必须保留基线并验证。
7. **跨平台认证不一致**：移动/Web 设备认证与桌面差异大，可能产生错误支持声明；需逐平台证据与 Unsupported 记录。
8. **误将插件隔离问题混入**：共享安全边界不能替代插件隔离证据；避免宣称静态插件为 sandbox。
9. **只做静态/正常路径验证**：缺少拒绝、绕过、错误审批、生产禁用等负例会让 PoC 虚假通过；需显式负例门槛。
10. **技术预选风险**：若 ADR 提前锁定协议/框架，会违反 Owner 边界并限制 PoC；所有具体技术保持待定。
11. **审计失败成为绕过路径**：审计写入失败、存储不可用或完整性异常时若仍允许高风险执行，会形成不可追溯绕过；要求失败关闭并保留拒绝/失败/未执行证据。
12. **高风险执行生命周期不完整**：审批过期/撤销、范围变化、执行中断/超时/部分失败/重试重放等未验证，可能造成重复执行或状态不一致；需行为矩阵证据。

## Required PoC Evidence

> 以下为未来 `PoC-SEC-01`（需另行 Owner 授权）的最低证据要求，当前未授权、未执行。

1. **威胁模型**：覆盖 Drive、DevTools、Agent、MCP 及相关 CLI/工具写入路径；列出资产、信任主体、信任边界、入口、动作类别（只读诊断/普通写入/高风险写入与命令执行等）、攻击面、失陷影响与安全假设。
2. **入口与动作映射表**：逐入口列出可执行动作/命令、现有 loopback token/origin 基线、拟议权限/范围/审批/审计/生产禁用要求；证明不存在未覆盖入口或旁路。
3. **正向证据**：
   - 本地只读诊断/验证工作流仍可用；
   - 被授权范围内动作可执行且产生正确审计记录；
   - 高风险动作在具备所需权限/范围与显式审批后可执行并留痕。
4. **负向证据（必须失败关闭）**：
   - 无 token/错误 token/错误 origin、loopback 外的未授权访问被拒绝；
   - 缺少/超出 scope 被拒绝；
   - 需要审批但缺少或被拒绝时不得执行；
   - 高风险写入/命令执行仅凭 loopback token 不得放行；
   - 生产配置/构建默认禁用全部远程访问入口（远程调试、远程 Drive/DevTools/Agent/MCP、跨设备/网络入口及经网络触发的写入/命令执行）；尝试开启未授权远程/设备入口被拒绝；
   - 尝试从任一入口绕过共享边界被拒绝（或明确记录为未覆盖风险，不得静默通过）。
5. **一致性证据**：同一语义在 Drive/DevTools/Agent/MCP 至少各有一个正例/负例；跨入口的拒绝与审计行为一致。
6. **审计证据**：审计记录至少包含可追溯的动作、入口、主体/范围、决策/审批结果与结果状态；需有完整性、访问控制与敏感信息最小化验证（具体存储/格式不预选）。
7. **基线回归证据**：现有 loopback token/origin 保护测试仍有效；未把未测试/跳过测试计为通过；`skip` 或环境不满足需显式报告，不能作为通过证据。
8. **诚实报告**：提供运行环境、命令、原始结果、失败/未测项；不得把 PoC 结果表述为产品支持或已实现。
9. **不预选技术**：PoC 不要求确定认证协议/权限框架/token 格式；若需比较选项，必须并列报告取舍与未决项。
10. **审计失败与失败关闭证据**：构造审计不可用、写入失败、存储/权限异常、记录不完整或完整性校验失败等失败场景；验证高风险写入/命令执行在无法可靠记录审计时被拒绝或停止，不静默放行，不把未审计执行记为成功；验证失败原因可观测、敏感信息不额外泄露，且拒绝/失败/未执行结果仍可追溯或明确报告审计缺口。具体故障分类与机制待 PoC 评估，不预选实现技术。
11. **高风险执行行为证据**：覆盖高风险写入/命令执行的完整生命周期行为，至少包括审批缺失/拒绝/过期/撤销、超出 scope、审计不可用、执行中断/超时/部分失败/重试、重复请求或重放（如适用）以及目标系统实际状态；证明失败关闭、无静默绕过、结果与审计记录一致，任何未覆盖或不确定行为须显式报告。不得在 PoC 前预选审批生命周期细节或执行策略。

## Acceptance / Exit Criteria

1. **Owner 批准（已完成）**：Owner 于 2026-12-30 正式批准本 ADR，接受其安全政策方向、边界不变量、待决问题与 PoC 门槛；审批范围见文末 `Owner Review Status: APPROVED`。
2. **PoC 证据通过**（在另行授权后）：`PoC-SEC-01` 完成上述正向、负向、一致性、审计、审计失败、高风险执行行为与基线回归证据，且失败/未覆盖项显式记录而非隐藏。
3. **无未经批准的技术锁定**：ADR/PoC 不预选认证协议、权限框架、token 格式、端口或角色细节；若提出具体建议，必须标明为待 Owner 选择并说明证据。
4. **边界可执行**：接受后的 ADR 能把 Drive/DevTools/Agent/MCP/CLI 的权限、范围、审批、审计与生产禁用要求映射到可验证的验收项；任何缺口保持开放而非宣称完成。
5. **不改变历史/合同**：不修改 Phase 1 历史证据、Architecture Contract v1、OD-01–OD-10 决定或 Q1–Q253 证据等级。
6. **实现前另批**：即使 ADR 接受，任何源码/协议/CLI/CI/测试修改仍需单独产品实现授权；PoC 也不会自动转成产品代码。

## Explicitly Deferred Decisions

- 认证协议、身份模型、token 格式/生命周期、设备注册/配对流程与密码学细节。
- 权限框架、策略语言、角色/主体/scope 的具体定义与粒度数；审批 UI/节点/自动化边界。
- 动作风险分级的具体分类与默认策略、审计格式/存储/保留周期/访问权限/完整性机制。
- 默认端口、传输协议、是否引入网关/共享层、跨入口协议收敛顺序与迁移细节。
- 移动/Web 支持平台顺序、设备认证实施方式、远程调试开放范围与分阶段里程碑。
- 与插件隔离/信任分级（ADR-04）及供应链治理（ADR-08）的接口细节；本 ADR 只定义共享边界要求。
- 是否以及何时执行 `PoC-SEC-01`、PoC 的实现方式与资源边界；当前均 **Not Granted**。
- 任何产品实现、测试、Cargo/feature、CI、脚本或部署变更；当前均 **Not Authorized**。
- 具体的 `Supported/Implemented` 声明与证据状态更新；保持未验证/未实现表述。

## Owner Review Status: APPROVED

Owner 于 2026-12-30 正式批准 ADR-05 — Security / DevTools / Agent Permission Boundary。审批依据：Owner 对提交 `1b87363b` 的 ADR-05 最终审阅裁定。

- ADR Status: APPROVED
- Owner Review Status: APPROVED
- Owner Approval Date: 2026-12-30
- 审批范围：
  1. Drive / DevTools / Agent / MCP / CLI 共享安全边界。
  2. 认证、权限、范围、显式审批和审计原则。
  3. AC-8 完整远程访问生产默认禁用约束。
  4. 高风险操作不得仅凭 loopback token 放行。
  5. 审计失败时高风险操作失败关闭原则。
  6. 高风险执行生命周期可追溯和失败关闭要求。
  7. Options 维度 2 的 A/B/C 可组合原则。
- 尚未选择的事项：
  - 具体认证协议、Token 格式及权限框架。
  - 安全边界的具体组织与执行架构。
  - 权限策略组合、优先级和冲突处理机制。
  - 具体审批生命周期与审计存储实现。
- PoC Authorization: NOT GRANTED
- Product Implementation Authorization: NOT GRANTED

ADR-05 获得正式批准不构成 PoC 授权、技术实现授权或产品实现授权。未运行任何 PoC、构建或平台测试，未修改任何产品实现、测试、依赖、CI 或 Phase 1 历史文件，未把任何具体技术方案标记为已批准。
