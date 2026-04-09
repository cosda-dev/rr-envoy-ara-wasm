//! rr-core-macros — Royal Standard Library (proc-macro crate)
//!
//! Provides mandatory macros for all Cosda Partners.
//! No Partner may redefine memory/authority/evidence primitives.
//!
//! Macro tiers:
//!   L0 Royal  : #[authority_gate], #[rac_export], ensure_invariant!
//!   L1 Economy: emit_apa!, transfer_apa!, log_alr!
//!   L2 System : define_ape!, royal_alloc!

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse_macro_input, parse::Parser,
    ItemFn, LitFloat, LitStr,
    punctuated::Punctuated, Token,
    meta::ParseNestedMeta,
};

mod authority_gate;
mod rac_export;
mod macros;

// ── Re-export proc macros ─────────────────────────────────────────────────────

/// Zero-trust authority gate.
/// Blocks execution if caller authority_level or ASC weight insufficient.
///
/// # Example
/// ```rust
/// #[authority_gate(min_level = "L3_prod", weight_required = 0.40)]
/// pub fn sensitive_op(ctx: &Context) -> Result<(), AuthorityError> { ... }
/// ```
#[proc_macro_attribute]
pub fn authority_gate(args: TokenStream, input: TokenStream) -> TokenStream {
    authority_gate::expand(args, input)
}

/// Auto-generates ABI descriptor + registers as RAC endpoint.
/// Wraps function with authority_gate at specified auth level.
///
/// # Example
/// ```rust
/// #[rac_export(name = "actor.compute", auth = "L2_edge")]
/// pub fn compute(input: Input) -> Output { ... }
/// ```
#[proc_macro_attribute]
pub fn rac_export(args: TokenStream, input: TokenStream) -> TokenStream {
    rac_export::expand(args, input)
}
