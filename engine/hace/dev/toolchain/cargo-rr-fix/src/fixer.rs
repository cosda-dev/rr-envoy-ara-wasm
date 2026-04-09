use anyhow::Result;
use syn::visit_mut::{self, VisitMut};
use syn::{parse_quote, ExprMacro, File, Item};

pub fn rewrite_source(input: &str) -> Result<String> {
    let mut ast: File = syn::parse_file(input)?;

    let mut fixer = AutoFixer;
    fixer.visit_file_mut(&mut ast);
    ensure_alloc(&mut ast);

    Ok(prettyplease::unparse(&ast))
}

struct AutoFixer;

impl VisitMut for AutoFixer {
    fn visit_expr_macro_mut(&mut self, node: &mut ExprMacro) {
        let name = node
            .mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();

        match name.as_str() {
            "format" => {
                let tokens = node.mac.tokens.clone();
                *node = parse_quote!({
                    let mut s = alloc::string::String::new();
                    core::fmt::write(&mut s, format_args!(#tokens)).ok();
                    s
                });
            }
            "println" => {
                let tokens = node.mac.tokens.clone();
                *node = parse_quote!(crate::log_stub(format_args!(#tokens)));
            }
            "dbg" => {
                let tokens = node.mac.tokens.clone();
                *node = parse_quote!({ #tokens });
            }
            _ => visit_mut::visit_expr_macro_mut(self, node),
        }
    }
}

fn ensure_alloc(file: &mut syn::File) {
    let has_alloc = file.items.iter().any(|i| {
        matches!(i, Item::ExternCrate(ec) if ec.ident == "alloc")
    });
    if !has_alloc {
        file.items.insert(0, parse_quote!(extern crate alloc;));
    }
}
