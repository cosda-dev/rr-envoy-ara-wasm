ROS Architecture v2 — Survey & Context Synthesis (scan .know/v2)

- Phạm vi: Quét t:\hace\.know\v2\* (infra/*, ros/*) để tổng hợp ngữ cảnh đầy đủ về ROS, ROS infra, engine, và AVS surface
- Mục tiêu: Cô đọng các nguyên lý, lớp hạ tầng, dòng chảy thực thi, thứ tự triển khai, và các luật bảo toàn; kèm liên kết nguồn để tra cứu nhanh

Tổng quan nhanh

- Vertical Trust Spine: AID → ACM → SRM → DAGE → Loader Verify → Seal Produce
- 6 trụ hạ tầng: core, dna, refine, bridge, loader, target
- 8 spaces: ho, ha, co, go, ao, as, eg, core
- 51 Macro Engines (Era 5) chia nhóm: input, process (4 phân nhóm), output, security/infra, federation/meta
- Triết lý: Fractal Invariance, Authority First, Evidence Everything, Teleport Integrity, Reality Veil

Hạ tầng v2 (ros/infra/*)

- Core (Authority & Memory Spine)
  - NKC 1.5.0: Judicial DAG Orchestrator (A→B→C→D→E, FROZEN) — quyết định, không thực thi
  - DAGE v0.2.0: no_std, deterministic DAG substrate (FlowBuilder, DagScheduler, FlowHash)
  - ACM: Authority Control Module (IPO), phát PermitToken, token/fuel gate
  - SRM: Schema Registry Module; AID: Identity root; SDM: Storage Delivery (fb/sb/rb)
  - HRH: Hook Register Hook; Hook model và authority matrix rõ ràng
  - Invariants: Không authority merge; NKC không policy; DAGE không authority; Phase E evidence emit async

- DNA (Evolution Gate)
  - FEH, RAD, RMB, Verdict; AGME (Mother identity), RMU (mutation governance), AMO Registry, FEG macros
  - Luật: DNA compile-time/pre-runtime registry; không gọi refine trực tiếp; mọi mutation có MutationEvent

- Refine (Execution Substrate)
  - HASI v1: thay WASI; mọi IO qua Authority Gate; cấm syscall thô
  - Haceto (Tokio async), Hacetime (Wasmtime sandbox, fuel metering), Hacedle (tensor), Hacetral (weights), Hace IO
  - Ranh giới: Refine không định nghĩa authority, không sign evidence, không register AMO trực tiếp
  - Luồng chuẩn: Core (Phase D) → CK ExecuteLayer → Haceto → Hacetime/Hacedle → HASI/Hace IO → Phase E evidence

- Bridge (Multi-runtime Diplomacy)
  - Phase 1: rust_dart (Safe Visibility), Phase 2: rust_python (Heavy tasks), Phase 3: rust_go (Network teleport)
  - ZeusFacade: điểm tiếp xúc duy nhất; copy-based streaming; no shared mutable memory (P1)
  - Doctrine: Bridge không tạo AID, không ghi SDM, không cầm Hacetime, không bypass Authority Gate

Royal Container (RCN) — Loader/Target

- Royal Container Spec v1.0: HACE-RYL magic, RoyalHeader (schema_id, realm, actor_aid_hash, evidence_root, payload_hash), EvidenceBundle (Merkle), RoyalSignature (Ed25519)
- Trust equation: Signature ∧ Schema∧ Evidence ∧ ActorAuthorized (tất cả bắt buộc)
- Verification pipeline (8 bước) — thứ tự tuyệt đối; mọi fail → HARD DROP + DAGE event
- Realms: ha, ho, overlap (overlap yêu cầu Dual-Seal); offline verification capability
- RCN Validator (implementation spec): 9 hard checks; mapping lỗi → hard drop code

Macro Engine Registry (51 engines, 8 spaces)

- Input: IOME, TUIE, RIPE, HADE, CLIE, MUSE
- Process (4 phân nhóm): knowledge_language (KRWE, ALPE, UGE, CAFE, COGME); identity_governance (DIME, QIDE, AIDE, FANE, ACM, RCME, GOVE, SRME); fractal_orchestration (NKC, CKM, FEME, OCE, MEME, EGME); remote_dag (RACE, RAX, DAGE, COME)
- Output: SDME, PLME, ESME, HAME, ARE; Interface & Presentation: WIME, RIME, ACME, FEPE, HACE
- Security/Infra: BSME, HOLE, PIME, TIME, HOME, RMRE, HIME
- Federation/Meta: HCME, META-SPINE, TOME, OSME, LSME
- Ưu tiên triển khai (phase 1): OCE, NKC, FEME, DIME, RCME, SDME, ALPE, MUSE, OSME, BSME

AVS → APE → ARE (Surface–Process–Execute)

- AVS (Authority Visual Surface)
  - Surface duy nhất HI Intent chạm vào; tạo AuthorityAssertionToken (AAT); render state; portal vs binding modes
  - Luật: Không tạo Authority; không tự nâng escalation; không giữ authority state; HRH-first

- APE (Actor Processing Engine)
  - Nhận ValidatedIntent từ HRH; Router → MutationPlan → RfnDispatch; module vs domain routing

- ARE (Actor Runtime Execute)
  - HRH (authority gate), DNA (legality), RFN (deterministic execution), NKC (phase orchestration), refine substrate
  - Không nhận direct call từ AVS; pipeline qua HRH → APE → DNA → NKC → RFN

- AAT Spec & Escalation Ladder
  - TTL≤30s, nonce one-time, Alue seal one-time; fields: subject_fid, artifact_id, hook_id, trust_snapshot, bio_proof, nonce, ttl_ms, issued_at, seal
  - Levels: E1 Minor, E2 Domain (bio), E3 Kernel (bio + dual seal), E4 Canon (multi-party, desktop-only)
  - SHook Registry: hook_id → rfn_id, required trust/grade, escalation

Luồng thực thi và Phase NKC

- HI Intent → AVS (compose AAT) → HRH (validate) → APE (route/plan) → DNA (legality) → NKC (A→E) → RFN (execute) → Evidence (_s_) → Reality Feedback → AVS
- Phase A/B/C/D/E (FROZEN); E4 EvidenceDispatch decoupled → _s_; cancel path qua ACM → ATD Cancelled

Thứ tự triển khai (Go/No-Go)

- Phase 1: AID → ACM → SRM → DAGE → SDM(fb)
- Phase 2: loader/royal (8-step), core/hrh, NKC 1.5 hoàn thiện (AAGA, RBC bridge)
- Phase 3: target/seal + package + crypto
- Phase 4: bridge/rust_dart (Safe Visibility), sau đó rust_python, rust_go khi điều kiện đạt
- Phase 5: DNA Evolution Gate; SDM(sb/rb) backends
- Cổng Go/No-Go: gate_1 (AID/ACM/SRM/DAGE/SDM fb pass) → gate_2 (loader 8/8) → gate_3 (loader stable 2w) → gate_4 (bridge P1 ok) → gate_5 (NKC stable)

Security & Sovereignty

- Không authority merge; Bridge là View Layer; AVS luật cứng (no self-escalate, HRH signal only)
- HASI thay WASI; cấm syscall thô; mọi IO qua authority tickets; fuel/token gate phải qua ACM
- RCN: authority-bound isolation (khác Docker/VM); cross-realm bắt buộc Dual-Seal

Khoảng trống & Ưu tiên (Master Index v2.1)

- Thiếu bắt buộc: core/time, core/state (thêm vào Phase 2)
- Khuyến nghị: core/trust, core/event (Phase 3)
- Tương lai: AMO Loader no_std (PI), FEH_HW + TPM, CBEC Bridge Protocol, Union Multisig, SIO formal spec

Đề xuất hành động (ngắn hạn)

- Hoàn thiện core/time và core/state; đóng băng API cho NKC 1.5
- Xây loader/royal theo 8 bước và tích hợp DAGE event emit
- Hiện thực RCN validator (validator.rs) và nối vào target/seal trước ký
- Chuẩn hoá HASI v1 bindings và enforce không-WASI trong refine
- Dựng rust_dart ZeusFacade + copy-stream; kiểm thử Safe Visibility (no shared mutable memory)

Liên kết nguồn (tra cứu nhanh)

- ROS Infrastructure v2 (tổng quan): [ROS-INFRA-V2-COMPLETE.md](file:///t:/hace/.know/v2/ROS-INFRA-V2-COMPLETE.md)
- Chỉ mục v2: [00-ros-infra-v2-index.ail](file:///t:/hace/.know/v2/infra/00-ros-infra-v2-index.ail)
- Core Spine: [01-core-spine.ail](file:///t:/hace/.know/v2/infra/01-core-spine.ail)
- Refine Substrate: [02-refine-substrate.ail](file:///t:/hace/.know/v2/infra/02-refine-substrate.ail)
- Bridge Diplomacy: [03-bridge-diplomacy.ail](file:///t:/hace/.know/v2/infra/03-bridge-diplomacy.ail)
- Royal Container Spec: [08-royal-container-spec.ail](file:///t:/hace/.know/v2/infra/08-royal-container-spec.ail)
- Phase Deploy Order: [09-phase-deploy-order.ail](file:///t:/hace/.know/v2/infra/09-phase-deploy-order.ail)
- RCN Spec: [10-rcn-spec.ail](file:///t:/hace/.know/v2/infra/10-rcn-spec.ail)
- RCN Validator Spec: [12-rcn-validator.ail](file:///t:/hace/.know/v2/infra/12-rcn-validator.ail)
- Macro Engine Registry: [macro-engine-registry.ail](file:///t:/hace/.know/v2/ros/macro-engine-registry.ail)
- AVS–APE–ARE Spec: [avs-ape-are-connection-spec.v1.0.ail](file:///t:/hace/.know/v2/ros/avs-ape-are-connection-spec.v1.0.ail)

