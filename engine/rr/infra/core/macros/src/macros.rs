//! Declarative macros: emit_apa!, royal_alloc!, ensure_invariant!
//!                     define_ape!, transfer_apa!, log_alr!
//!
//! All macros are no_std compatible.
//! Include via: use rr_core_macros::*;

/// Emit APA (Actor Performance Artifact) evidence bundle.
/// Non-blocking — pushes to ALR buffer, batch-flushed to Poly Ledger.
///
/// # Usage
/// ```rust
/// let alr_ref = emit_apa!(
///     actor_id: ctx.actor_id(),
///     action:   "transfer_value",
///     input_feh:  feh!(input),
///     output_feh: feh!(result),
/// );
/// ```
#[macro_export]
macro_rules! emit_apa {
    (
        actor_id:   $actor:expr,
        action:     $action:expr,
        input_feh:  $i_feh:expr,
        output_feh: $o_feh:expr $(,)?
    ) => {{
        ::rr_runtime::evidence::push_apa(
            $actor,
            $action,
            $i_feh,
            $o_feh,
        )
    }};
}

/// Compute Feature Entity Hash (FEH) of a value.
/// Deterministic SHA256 over serialized bytes.
#[macro_export]
macro_rules! feh {
    ($val:expr) => {{
        ::rr_runtime::hash::feh_of($val)
    }};
}

/// Royal memory allocator — authority-tagged, TEE-safe.
/// Every allocation carries an AuthorityId for leak tracking.
///
/// # Usage
/// ```rust
/// let ptr = royal_alloc!(size: 1024, authority: ctx.authority_id());
/// ```
#[macro_export]
macro_rules! royal_alloc {
    (size: $size:expr, authority: $auth:expr $(,)?) => {{
        ::rr_runtime::memory::alloc_tagged($size, $auth)
    }};
}

/// Paired dealloc — verifies authority matches original allocation.
#[macro_export]
macro_rules! royal_dealloc {
    (ptr: $ptr:expr, authority: $auth:expr $(,)?) => {{
        ::rr_runtime::memory::dealloc_tagged($ptr, $auth)
    }};
}

/// Governance invariant assertion.
/// On violation: emit evidence → QUARANTINE → evidence-emitting panic.
///
/// # Usage
/// ```rust
/// ensure_invariant!(
///     !ctx.authority.is_escalated(),
///     "AUTH-BOUND-001",
///     "Runtime attempted authority escalation",
/// );
/// ```
#[macro_export]
macro_rules! ensure_invariant {
    ($cond:expr, $inv_id:literal, $msg:literal $(,)?) => {{
        if !($cond) {
            ::rr_runtime::evidence::emit_invariant_violation(
                $inv_id,
                $msg,
                file!(),
                line!(),
            );
            ::rr_runtime::state::transition_quarantine($inv_id);
            // atd evidence-emitting panic (not silent)
            panic!(concat!("INVARIANT_VIOLATED [", $inv_id, "]: ", $msg));
        }
    }};
}

/// Declare + register an APE (Actor Processing Engine).
/// Auto-binds to SDM registry + RAC registry at startup.
///
/// # Usage
/// ```rust
/// define_ape!(
///     name:         "finance.processor",
///     version:      "1.0.0",
///     capabilities: [Compute, Store, Emit],
/// );
/// ```
#[macro_export]
macro_rules! define_ape {
    (
        name:         $name:literal,
        version:      $version:literal,
        capabilities: [$($cap:ident),* $(,)?] $(,)?
    ) => {{
        ::rr_runtime::ape::register(
            $name,
            $version,
            &[$(::rr_runtime::ape::Capability::$cap),*],
        )
    }};
}

/// Transfer APA value between actors.
/// Guards: balance check → RCM contract resolve → emit APA evidence.
///
/// # Usage
/// ```rust
/// transfer_apa!(
///     from:         ctx.actor_id(),
///     to:           service_id,
///     amount:       fee,
///     contract_ref: service_contract,
/// );
/// ```
#[macro_export]
macro_rules! transfer_apa {
    (
        from:         $from:expr,
        to:           $to:expr,
        amount:       $amount:expr,
        contract_ref: $contract:expr $(,)?
    ) => {{
        // L0: balance invariant
        ensure_invariant!(
            ::rr_runtime::economy::balance_of($from) >= $amount,
            "ECO-001",
            "Insufficient balance for transfer",
        );
        // L1: RCM contract resolve
        let _resolution = ::rr_runtime::rcm::resolve($contract)?;
        // L2: execute transfer
        let result = ::rr_runtime::economy::transfer($from, $to, $amount)?;
        // L3: emit evidence
        emit_apa!(
            actor_id:   $from,
            action:     "transfer_apa",
            input_feh:  feh!($amount),
            output_feh: feh!(result),
        );
        result
    }};
}

/// Async non-blocking ledger write to ALR buffer.
/// Batch-flushed to Poly Ledger per ScheduleTick.
///
/// # Usage
/// ```rust
/// log_alr!(
///     level:      AlrLevel::Info,
///     event_kind: "state_transition",
///     payload:    state_snapshot,
/// );
/// ```
#[macro_export]
macro_rules! log_alr {
    (
        level:      $level:expr,
        event_kind: $kind:expr,
        payload:    $payload:expr $(,)?
    ) => {{
        ::rr_runtime::ledger::push_alr(
            $level,
            $kind,
            &$payload,
        )
    }};
}
