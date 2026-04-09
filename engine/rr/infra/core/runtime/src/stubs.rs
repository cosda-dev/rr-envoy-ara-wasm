//! Stub modules — state, ape, rac, rcm, economy, ledger, tpm.
//! Each is a minimal stub for macro injection. Full impl = Phase 2.

// ── state ────────────────────────────────────────────────────────────────────
pub mod state {
    /// Transition runtime to QUARANTINE state.
    /// Called by ensure_invariant! on violation.
    pub fn transition_quarantine(inv_id: &'static str) {
        // TODO: set global ARE state → QUARANTINE
        // emit state transition evidence
        let _ = inv_id;
    }
}

// ── ape ──────────────────────────────────────────────────────────────────────
pub mod ape {
    #[derive(Debug, Clone, Copy)]
    pub enum Capability { Compute, Store, Emit, Govern, Bridge }

    /// Register APE in global SDM + RAC registries.
    pub fn register(name: &'static str, version: &'static str, caps: &[Capability]) {
        // TODO: SDM registry bind + RAC registry bind
        let _ = (name, version, caps);
    }
}

// ── rac ──────────────────────────────────────────────────────────────────────
pub mod rac {
    /// Register function as RAC endpoint.
    pub fn register_endpoint<F>(name: &'static str, auth: &'static str, _f: &F)
    where F: Fn() { // TODO: generic fn signature
        let _ = (name, auth);
    }
}

// ── rcm ──────────────────────────────────────────────────────────────────────
pub mod rcm {
    pub struct RuleResolution { pub resolved: bool }

    pub fn resolve(contract_ref: u64) -> Result<RuleResolution, crate::authority::AuthorityError> {
        let _ = contract_ref;
        Ok(RuleResolution { resolved: true })
    }
}

// ── economy ──────────────────────────────────────────────────────────────────
pub mod economy {
    pub fn balance_of(_actor: u64) -> u64 { u64::MAX } // stub: always sufficient
    pub fn transfer(from: u64, to: u64, amount: u64) -> Result<u64, crate::authority::AuthorityError> {
        let _ = (from, to, amount);
        Ok(amount)
    }
}

// ── ledger ───────────────────────────────────────────────────────────────────
pub mod ledger {
    #[derive(Debug, Clone, Copy)]
    pub enum AlrLevel { Trace, Debug, Info, Warn, Error, Critical }

    pub fn push_alr(level: AlrLevel, event_kind: &'static str, payload: &[u8]) {
        let _ = (level, event_kind, payload);
        // TODO: push to ALR ring buffer → batch flush → PL
    }
}

// ── tpm ──────────────────────────────────────────────────────────────────────
pub mod tpm {
    /// Hook for SGX / SEV / TrustZone quote verification.
    pub fn verify_quote(quote: &[u8]) -> bool {
        let _ = quote;
        true // Phase 2: tee_attest::verify
    }
}
