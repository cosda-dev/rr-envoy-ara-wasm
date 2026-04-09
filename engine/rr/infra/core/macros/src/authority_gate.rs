//! #[authority_gate] — Zero-trust enforcement proc macro.
//!
//! Injects: authority_level check → ASC weight check → signature verify
//! On failure: emit evidence log → return AuthorityError (no panic in prod).

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitFloat, LitStr, Ident};

/// Parsed arguments for #[authority_gate(...)]
struct GateArgs {
    /// Minimum authority level: L1_nano | L2_edge | L3_prod | L4_gov
    min_level: String,
    /// Minimum ASC consensus weight: 0.0..1.0
    weight_required: f32,
    /// Optional whitelist roles e.g. ["HI", "TI"]
    roles: Vec<String>,
}

impl Default for GateArgs {
    fn default() -> Self {
        Self {
            min_level: "L3_prod".into(),
            weight_required: 0.40,
            roles: vec![],
        }
    }
}

fn parse_args(args: TokenStream) -> GateArgs {
    let mut out = GateArgs::default();
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("min_level") {
            let val: LitStr = meta.value()?.parse()?;
            out.min_level = val.value();
        } else if meta.path.is_ident("weight_required") {
            let val: LitFloat = meta.value()?.parse()?;
            out.weight_required = val.base10_parse()?;
        }
        Ok(())
    });
    let _ = syn::parse::Parser::parse(parser, args);
    out
}

pub fn expand(args: TokenStream, input: TokenStream) -> TokenStream {
    let parsed = parse_args(args);
    let func   = parse_macro_input!(input as ItemFn);

    let fn_name   = &func.sig.ident;
    let fn_name_s = fn_name.to_string();
    let vis       = &func.vis;
    let sig       = &func.sig;
    let block     = &func.block;

    let min_level       = &parsed.min_level;
    let weight_required = parsed.weight_required;

    let expanded = quote! {
        #vis #sig {
            // ── L0: Authority level check ─────────────────────────────────
            {
                let level_ok = ::rr_runtime::authority::check_level(
                    ctx.authority_level(),
                    #min_level,
                );
                if !level_ok {
                    ::rr_runtime::evidence::emit_violation(
                        #fn_name_s,
                        "AUTHORITY_LEVEL_INSUFFICIENT",
                    );
                    return Err(::rr_runtime::authority::AuthorityError::InsufficientLevel {
                        required: #min_level,
                        got: ctx.authority_level(),
                    });
                }
            }

            // ── L1: ASC consensus weight check ───────────────────────────
            {
                let weight_ok = ::rr_runtime::asc::check_weight(
                    ctx.asc_weight(),
                    #weight_required,
                );
                if !weight_ok {
                    ::rr_runtime::evidence::emit_violation(
                        #fn_name_s,
                        "ASC_WEIGHT_INSUFFICIENT",
                    );
                    return Err(::rr_runtime::authority::AuthorityError::AscWeightFail {
                        required: #weight_required,
                        got: ctx.asc_weight(),
                    });
                }
            }

            // ── L2: Signature verify ──────────────────────────────────────
            {
                let sig_ok = ::rr_runtime::signature::verify(
                    ctx.payload_hash(),
                    ctx.signature(),
                );
                if !sig_ok {
                    ::rr_runtime::evidence::emit_violation(
                        #fn_name_s,
                        "SIGNATURE_INVALID",
                    );
                    return Err(::rr_runtime::authority::AuthorityError::SignatureInvalid);
                }
            }

            // ── EXECUTE ───────────────────────────────────────────────────
            let __result = (|| #block)();

            // ── EMIT APA EVIDENCE ─────────────────────────────────────────
            ::rr_runtime::evidence::emit_apa(#fn_name_s, &__result);

            __result
        }
    };

    TokenStream::from(expanded)
}
