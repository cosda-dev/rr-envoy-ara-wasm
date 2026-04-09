//! #[rac_export] — Auto-generate RAC ABI descriptor + register endpoint.
//!
//! Wraps function with authority_gate at specified auth level.
//! Exposes function as Global RAC Capability callable via A2A/API/WS/RPC/Stream.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr};

struct RacArgs {
    name: String,
    auth: String,
}

impl Default for RacArgs {
    fn default() -> Self {
        Self {
            name: String::new(),
            auth: "L2_edge".into(),
        }
    }
}

fn parse_args(args: TokenStream) -> RacArgs {
    let mut out = RacArgs::default();
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("name") {
            let val: LitStr = meta.value()?.parse()?;
            out.name = val.value();
        } else if meta.path.is_ident("auth") {
            let val: LitStr = meta.value()?.parse()?;
            out.auth = val.value();
        }
        Ok(())
    });
    let _ = syn::parse::Parser::parse(parser, args);
    out
}

pub fn expand(args: TokenStream, input: TokenStream) -> TokenStream {
    let parsed  = parse_args(args);
    let func    = parse_macro_input!(input as ItemFn);
    let fn_name = &func.sig.ident;
    let rac_name = &parsed.name;
    let auth     = &parsed.auth;

    // Generate register fn name: <fn>__rac_register
    let register_fn = quote::format_ident!("{}__{}", fn_name, "rac_register");

    let expanded = quote! {
        // Original function (authority_gate auto-wrapped at RAC level)
        #[::rr_core_macros::authority_gate(min_level = #auth, weight_required = 0.30)]
        #func

        /// Auto-generated: register this function as RAC endpoint.
        /// Called at startup by RAC registry initializer.
        #[allow(non_snake_case)]
        pub fn #register_fn() {
            ::rr_runtime::rac::register_endpoint(
                #rac_name,               // endpoint name
                #auth,                   // required auth level
                &#fn_name,               // function pointer
            );
        }
    };

    TokenStream::from(expanded)
}
