//! # SRB Orchestrator - Unified Projection Engine
//!
//! Path: `<space>:/e/srb/orch.rs`
//!
//! ## Vai trò (Role)
//!
//! Orchestrator điều phối projection pipeline từ SRB commits
//! đến 3 engines: QIDE (identity), HKTE (knowledge), ACME (consensus).
//!
//! ## Nguyên tắc (Principles)
//!
//! - **Deterministic**: Cùng input → cùng output
//! - **Projection-only**: Không mutate SRB kernel
//! - **Idempotent**: Apply N lần = apply 1 lần
//! - **Replay-safe**: Có thể replay events an toàn
//! - **Sequential**: QIDE → HKTE → ACME (theo thứ tự)
//!
//! ## Era 5 Alignment
//!
//! - Authority boundary: Projection layer tách biệt kernel
//! - HLC-based causal ordering
//! - Avaty weight cho ACME quorum validation
//! - Trait-based engine isolation
//!
//! ## Contract
//!
//! - Input: `SrbCommitEvent`
//! - Process: Sequential projection pipeline
//! - Output: `ProjectionStatus`

#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::fmt::{self, Debug};

// ============================================================================
// Core Types
// ============================================================================

/// 32-byte hash value (SHA3-256 output)
pub type Bytes32 = [u8; 32];

/// 64-byte signature (Ed25519)
pub type Bytes64 = [u8; 64];

/// Slot number trong SRB
pub type Slot = u64;

/// Hybrid Logical Clock timestamp
pub type Hlc = u64;

/// Avaty weight (consensus weight)
pub type Weight = u128;

/// Epoch number trong Ahron
pub type Epoch = u64;

// ============================================================================
// Projection Status
// ============================================================================

/// Kết quả của một projection operation
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionStatus {
    /// Projection thành công apply
    Applied,
    
    /// Projection bị skip (thường do idempotency)
    Skipped,
    
    /// Conflict xảy ra (causal ordering vi phạm)
    Conflict,
    
    /// Receipt không hợp lệ (quorum không đạt)
    ReceiptInvalid,
    
    /// Lỗi khác
    Error,
}

impl fmt::Display for ProjectionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Applied => write!(f, "Applied"),
            Self::Skipped => write!(f, "Skipped"),
            Self::Conflict => write!(f, "Conflict"),
            Self::ReceiptInvalid => write!(f, "ReceiptInvalid"),
            Self::Error => write!(f, "Error"),
        }
    }
}

// ============================================================================
// Orchestrator State Machine
// ============================================================================

/// State của orchestrator trong projection pipeline
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrchState {
    /// Idle, chờ event
    Idle,
    
    /// Đang xử lý QIDE projection
    QidePhase,
    
    /// Đang xử lý HKTE projection
    HktePhase,
    
    /// Đang xử lý ACME projection
    AcmePhase,
    
    /// Hoàn tất toàn bộ pipeline
    Finalized,
    
    /// Lỗi xảy ra, cần rollback
    Error,
}

impl fmt::Display for OrchState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Idle => write!(f, "Idle"),
            Self::QidePhase => write!(f, "QidePhase"),
            Self::HktePhase => write!(f, "HktePhase"),
            Self::AcmePhase => write!(f, "AcmePhase"),
            Self::Finalized => write!(f, "Finalized"),
            Self::Error => write!(f, "Error"),
        }
    }
}

// ============================================================================
// Event Schema
// ============================================================================

/// SRB commit event - input cho projection pipeline
///
/// ## Fields
///
/// - `commit_id`: Unique identifier của commit
/// - `slot`: Slot number trong SRB
/// - `root_hash`: Merkle root của commit
/// - `actor_id`: QPID của actor (hash form)
/// - `receipt_ref`: Reference đến ACME receipt (optional)
/// - `hlc`: Hybrid Logical Clock timestamp
/// - `avaty_weight`: Consensus weight tại thời điểm commit
/// - `ahron_epoch`: Epoch number
#[derive(Clone, Debug)]
pub struct SrbCommitEvent {
    /// Commit identifier (deterministic hash)
    pub commit_id: Bytes32,
    
    /// Slot number (sequential)
    pub slot: Slot,
    
    /// Root hash của commit content
    pub root_hash: Bytes32,
    
    /// Actor QPID (hash form để đảm bảo fixed size)
    pub actor_id: Bytes32,
    
    /// Optional reference đến ACME receipt
    pub receipt_ref: Option<Bytes32>,
    
    /// HLC timestamp (causal ordering)
    pub hlc: Hlc,
    
    /// Avaty weight snapshot
    pub avaty_weight: Weight,
    
    /// Ahron epoch
    pub ahron_epoch: Epoch,
}

// ============================================================================
// Projection Result
// ============================================================================

/// Kết quả từ một projection operation
#[derive(Clone, Debug)]
pub struct ProjectionResult {
    /// Deterministic projection ID
    pub projection_id: Bytes32,
    
    /// Status của projection
    pub status: ProjectionStatus,
    
    /// Optional index reference (engine-specific)
    pub index_ref: Option<Bytes32>,
    
    /// Optional error message
    pub error: Option<&'static str>,
}

impl ProjectionResult {
    /// Create success result
    pub fn success(projection_id: Bytes32, index_ref: Option<Bytes32>) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Applied,
            index_ref,
            error: None,
        }
    }
    
    /// Create skipped result (idempotency)
    pub fn skipped(projection_id: Bytes32) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Skipped,
            index_ref: None,
            error: Some("Projection already applied"),
        }
    }
    
    /// Create conflict result
    pub fn conflict(projection_id: Bytes32, reason: &'static str) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Conflict,
            index_ref: None,
            error: Some(reason),
        }
    }
    
    /// Create error result
    pub fn error(projection_id: Bytes32, reason: &'static str) -> Self {
        Self {
            projection_id,
            status: ProjectionStatus::Error,
            index_ref: None,
            error: Some(reason),
        }
    }
}

// ============================================================================
// Engine Traits (Sandboxed Projection)
// ============================================================================

/// QIDE Engine trait - Identity projection
///
/// ## Responsibilities
///
/// - Update QPID graph
/// - Materialize identity edges
/// - Persist QIB (QID Binding Records)
///
/// ## Deterministic Rule
///
/// `projection_id = hash(qpid || srb_commit_id)`
pub trait QideEngine {
    /// Project identity từ SRB commit
    ///
    /// ## IPO Pattern
    ///
    /// **Input**: Validate commit, check QPID exists
    /// **Process**: Create/update QIB, materialize edges
    /// **Output**: Return projection result, emit events
    fn project_identity(
        &mut self,
        event: &SrbCommitEvent,
    ) -> ProjectionResult;
    
    /// Rollback projection (nếu cần)
    fn rollback_projection(
        &mut self,
        projection_id: &Bytes32,
    ) -> Result<(), &'static str>;
}

/// HKTE Engine trait - Knowledge projection
///
/// ## Responsibilities
///
/// - Extract knowledge tokens từ content
/// - CRDT merge vào knowledge graph
/// - Update semantic index
///
/// ## Deterministic Rule
///
/// `projection_id = hash(root_hash || hlc_timestamp)`
pub trait HkteEngine {
    /// Project knowledge từ SRB commit
    ///
    /// ## IPO Pattern
    ///
    /// **Input**: Validate commit, check HLC causal order
    /// **Process**: Extract tokens, CRDT merge, index
    /// **Output**: Return projection result, emit events
    fn project_knowledge(
        &mut self,
        event: &SrbCommitEvent,
    ) -> ProjectionResult;
    
    /// Rollback projection (nếu cần)
    fn rollback_projection(
        &mut self,
        projection_id: &Bytes32,
    ) -> Result<(), &'static str>;
}

/// ACME Engine trait - Consensus projection
///
/// ## Responsibilities
///
/// - Validate consensus receipt
/// - Verify quorum weight (ASC weighted)
/// - Attach receipt to QCA
/// - Persist ARB (ACME Resource Binding)
///
/// ## Deterministic Rule
///
/// `projection_id = hash(receipt_ref || avaty_weight)`
pub trait AcmeEngine {
    /// Attach receipt từ SRB commit
    ///
    /// ## IPO Pattern
    ///
    /// **Input**: Validate receipt signature, check quorum
    /// **Process**: Create ARB, attach to QCA
    /// **Output**: Return projection result, emit events
    fn attach_receipt(
        &mut self,
        event: &SrbCommitEvent,
    ) -> ProjectionResult;
    
    /// Rollback projection (nếu cần)
    fn rollback_projection(
        &mut self,
        projection_id: &Bytes32,
    ) -> Result<(), &'static str>;
}

// ============================================================================
// Projection Hasher Trait
// ============================================================================

/// Trait cho deterministic hashing
///
/// ## Requirement
///
/// - Same input → same output
/// - No hidden state
/// - Crypto-grade hash (SHA3-256 recommended)
pub trait ProjectionHasher {
    /// Hash input bytes thành Bytes32
    fn hash(input: &[u8]) -> Bytes32;
}

// ============================================================================
// SRB Orchestrator
// ============================================================================

/// Main orchestrator điều phối projection pipeline
///
/// ## Type Parameters
///
/// - `Q`: QideEngine implementation
/// - `H`: HkteEngine implementation
/// - `A`: AcmeEngine implementation
/// - `P`: ProjectionHasher implementation
///
/// ## State Machine
///
/// ```text
/// Idle → QidePhase → HktePhase → AcmePhase → Finalized
///            ↓           ↓            ↓
///          Error ← Error ← Error
/// ```
///
/// ## Invariants
///
/// 1. No kernel mutation (projection-only)
/// 2. Deterministic projection_id
/// 3. Idempotent (caller must guard replay)
/// 4. Engine isolation via trait boundary
pub struct SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    /// Current state của orchestrator
    pub state: OrchState,
    
    /// QIDE engine instance
    pub qide: Q,
    
    /// HKTE engine instance
    pub hkte: H,
    
    /// ACME engine instance
    pub acme: A,
    
    /// Phantom data cho ProjectionHasher
    pub _marker: core::marker::PhantomData<P>,
    
    /// Projection history (cho idempotency check)
    /// Vec<(projection_id, slot)>
    pub projection_history: Vec<(Bytes32, Slot)>,
    
    /// Max history size (để tránh unbounded growth)
    pub max_history_size: usize,
}

impl<Q, H, A, P> SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    /// Create orchestrator mới
    ///
    /// ## Parameters
    ///
    /// - `qide`: QIDE engine instance
    /// - `hkte`: HKTE engine instance
    /// - `acme`: ACME engine instance
    /// - `max_history`: Max số projections lưu trong history
    pub fn new(
        qide: Q,
        hkte: H,
        acme: A,
        max_history: usize,
    ) -> Self {
        Self {
            state: OrchState::Idle,
            qide,
            hkte,
            acme,
            _marker: core::marker::PhantomData,
            projection_history: Vec::new(),
            max_history_size: max_history,
        }
    }
    
    /// Process một SRB commit event qua toàn bộ pipeline
    ///
    /// ## IPO Pattern
    ///
    /// **Input**: Validate event, check idempotency
    /// **Process**: Sequential QIDE → HKTE → ACME
    /// **Output**: Final status, audit log
    ///
    /// ## State Transitions
    ///
    /// ```text
    /// Idle → QidePhase → HktePhase → AcmePhase → Finalized
    /// ```
    ///
    /// Nếu có lỗi ở bất kỳ phase nào → Error state
    ///
    /// ## Deterministic Guarantee
    ///
    /// Cùng `SrbCommitEvent` → cùng kết quả
    ///
    /// ## Idempotency
    ///
    /// Caller phải check `projection_id` trước khi gọi
    /// để tránh duplicate processing.
    pub fn process(&mut self, event: &SrbCommitEvent) -> ProjectionStatus {
        // ===== INPUT STAGE =====
        
        // Compute deterministic projection_id
        let projection_id = Self::compute_projection_id::<P>(event);
        
        // Check idempotency
        if self.is_projection_applied(&projection_id) {
            return ProjectionStatus::Skipped;
        }
        
        // ===== PROCESS STAGE =====
        
        // Phase 1: QIDE
        self.state = OrchState::QidePhase;
        let qide_result = self.qide.project_identity(event);
        
        if qide_result.status == ProjectionStatus::Conflict {
            self.state = OrchState::Error;
            return ProjectionStatus::Conflict;
        }
        
        if qide_result.status == ProjectionStatus::Error {
            self.state = OrchState::Error;
            return ProjectionStatus::Error;
        }
        
        // Phase 2: HKTE
        self.state = OrchState::HktePhase;
        let hkte_result = self.hkte.project_knowledge(event);
        
        if hkte_result.status == ProjectionStatus::Conflict {
            self.state = OrchState::Error;
            // Rollback QIDE
            let _ = self.qide.rollback_projection(&qide_result.projection_id);
            return ProjectionStatus::Conflict;
        }
        
        if hkte_result.status == ProjectionStatus::Error {
            self.state = OrchState::Error;
            // Rollback QIDE
            let _ = self.qide.rollback_projection(&qide_result.projection_id);
            return ProjectionStatus::Error;
        }
        
        // Phase 3: ACME (optional nếu có receipt)
        if event.receipt_ref.is_some() {
            self.state = OrchState::AcmePhase;
            let acme_result = self.acme.attach_receipt(event);
            
            if acme_result.status == ProjectionStatus::ReceiptInvalid {
                self.state = OrchState::Error;
                // Rollback HKTE và QIDE
                let _ = self.hkte.rollback_projection(&hkte_result.projection_id);
                let _ = self.qide.rollback_projection(&qide_result.projection_id);
                return ProjectionStatus::ReceiptInvalid;
            }
            
            if acme_result.status == ProjectionStatus::Error {
                self.state = OrchState::Error;
                // Rollback HKTE và QIDE
                let _ = self.hkte.rollback_projection(&hkte_result.projection_id);
                let _ = self.qide.rollback_projection(&qide_result.projection_id);
                return ProjectionStatus::Error;
            }
        }
        
        // ===== OUTPUT STAGE =====
        
        // Mark projection as applied
        self.record_projection(projection_id, event.slot);
        
        // Transition to Finalized
        self.state = OrchState::Finalized;
        
        ProjectionStatus::Applied
    }
    
    /// Compute deterministic projection_id từ event
    ///
    /// ## Formula
    ///
    /// ```text
    /// projection_id = hash(
    ///     commit_id || 
    ///     root_hash || 
    ///     slot || 
    ///     hlc
    /// )
    /// ```
    ///
    /// ## Guarantee
    ///
    /// Same event → same projection_id
    fn compute_projection_id<Ph: ProjectionHasher>(
        event: &SrbCommitEvent,
    ) -> Bytes32 {
        let mut buf = Vec::new();
        buf.extend_from_slice(&event.commit_id);
        buf.extend_from_slice(&event.root_hash);
        buf.extend_from_slice(&event.slot.to_le_bytes());
        buf.extend_from_slice(&event.hlc.to_le_bytes());
        Ph::hash(&buf)
    }
    
    /// Check xem projection đã được apply chưa
    fn is_projection_applied(&self, projection_id: &Bytes32) -> bool {
        self.projection_history
            .iter()
            .any(|(id, _)| id == projection_id)
    }
    
    /// Record projection vào history
    fn record_projection(&mut self, projection_id: Bytes32, slot: Slot) {
        // Add to history
        self.projection_history.push((projection_id, slot));
        
        // Trim history nếu quá lớn (FIFO)
        while self.projection_history.len() > self.max_history_size {
            self.projection_history.remove(0);
        }
    }
    
    /// Reset orchestrator về Idle state
    pub fn reset(&mut self) {
        self.state = OrchState::Idle;
    }
    
    /// Get current state
    pub fn get_state(&self) -> OrchState {
        self.state
    }
    
    /// Clear projection history (cẩn thận - có thể phá idempotency)
    pub fn clear_history(&mut self) {
        self.projection_history.clear();
    }
    
    /// Get projection history size
    pub fn history_size(&self) -> usize {
        self.projection_history.len()
    }
}

// ============================================================================
// Batch Processing
// ============================================================================

impl<Q, H, A, P> SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    /// Process batch của events
    ///
    /// ## Behavior
    ///
    /// - Process từng event tuần tự
    /// - Nếu có lỗi → dừng và return errors
    /// - Idempotency được maintain qua toàn bộ batch
    ///
    /// ## Returns
    ///
    /// Vec<(event_index, status)>
    pub fn process_batch(
        &mut self,
        events: &[SrbCommitEvent],
    ) -> Vec<(usize, ProjectionStatus)> {
        let mut results = Vec::new();
        
        for (idx, event) in events.iter().enumerate() {
            let status = self.process(event);
            results.push((idx, status));
            
            // Stop on error
            if status == ProjectionStatus::Error 
                || status == ProjectionStatus::Conflict 
            {
                break;
            }
        }
        
        results
    }
}

// ============================================================================
// Debug Implementation
// ============================================================================

impl<Q, H, A, P> Debug for SrbOrchestrator<Q, H, A, P>
where
    Q: QideEngine,
    H: HkteEngine,
    A: AcmeEngine,
    P: ProjectionHasher,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SrbOrchestrator")
            .field("state", &self.state)
            .field("history_size", &self.projection_history.len())
            .field("max_history_size", &self.max_history_size)
            .finish()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    // Mock implementations cho testing
    
    struct MockQideEngine;
    impl QideEngine for MockQideEngine {
        fn project_identity(&mut self, event: &SrbCommitEvent) -> ProjectionResult {
            ProjectionResult::success([0u8; 32], Some(event.commit_id))
        }
        
        fn rollback_projection(&mut self, _: &Bytes32) -> Result<(), &'static str> {
            Ok(())
        }
    }
    
    struct MockHkteEngine;
    impl HkteEngine for MockHkteEngine {
        fn project_knowledge(&mut self, event: &SrbCommitEvent) -> ProjectionResult {
            ProjectionResult::success([1u8; 32], Some(event.commit_id))
        }
        
        fn rollback_projection(&mut self, _: &Bytes32) -> Result<(), &'static str> {
            Ok(())
        }
    }
    
    struct MockAcmeEngine;
    impl AcmeEngine for MockAcmeEngine {
        fn attach_receipt(&mut self, event: &SrbCommitEvent) -> ProjectionResult {
            ProjectionResult::success([2u8; 32], Some(event.commit_id))
        }
        
        fn rollback_projection(&mut self, _: &Bytes32) -> Result<(), &'static str> {
            Ok(())
        }
    }
    
    struct MockHasher;
    impl ProjectionHasher for MockHasher {
        fn hash(input: &[u8]) -> Bytes32 {
            let mut result = [0u8; 32];
            let len = core::cmp::min(input.len(), 32);
            result[..len].copy_from_slice(&input[..len]);
            result
        }
    }
    
    fn create_test_event() -> SrbCommitEvent {
        SrbCommitEvent {
            commit_id: [1u8; 32],
            slot: 42,
            root_hash: [2u8; 32],
            actor_id: [3u8; 32],
            receipt_ref: None,
            hlc: 1000,
            avaty_weight: 100,
            ahron_epoch: 1,
        }
    }
    
    #[test]
    fn test_orchestrator_creation() {
        let orch = SrbOrchestrator::<MockQideEngine, MockHkteEngine, MockAcmeEngine, MockHasher>::new(
            MockQideEngine,
            MockHkteEngine,
            MockAcmeEngine,
            1024,
        );
        
        assert_eq!(orch.state, OrchState::Idle);
        assert_eq!(orch.history_size(), 0);
    }
    
    #[test]
    fn test_process_success() {
        let mut orch = SrbOrchestrator::new(
            MockQideEngine,
            MockHkteEngine,
            MockAcmeEngine,
            1024,
        );
        
        let event = create_test_event();
        let status = orch.process(&event);
        
        assert_eq!(status, ProjectionStatus::Applied);
        assert_eq!(orch.state, OrchState::Finalized);
        assert_eq!(orch.history_size(), 1);
    }
    
    #[test]
    fn test_idempotency() {
        let mut orch = SrbOrchestrator::new(
            MockQideEngine,
            MockHkteEngine,
            MockAcmeEngine,
            1024,
        );
        
        let event = create_test_event();
        
        // First process
        let status1 = orch.process(&event);
        assert_eq!(status1, ProjectionStatus::Applied);
        
        // Second process (should be skipped)
        let status2 = orch.process(&event);
        assert_eq!(status2, ProjectionStatus::Skipped);
    }
}
