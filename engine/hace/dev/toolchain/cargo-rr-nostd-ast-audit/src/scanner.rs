use anyhow::{Context, Result};
use cargo_metadata::MetadataCommand;
use quote::quote;
use std::path::Path;
use syn::visit::Visit;
use syn::{ExprLit, ExprMacro, ExprMethodCall, File, Item, Lit, Path as SynPath, Type};
use walkdir::WalkDir;

use crate::finding::Finding;
use crate::symbols::SymbolTable;

#[derive(Debug)]
pub struct WorkspaceInfo {
    pub packages: Vec<String>,
}

pub fn load_workspace(path: &Path) -> Result<WorkspaceInfo> {
    let metadata = MetadataCommand::new()
        .current_dir(path)
        .exec()
        .with_context(|| format!("cargo metadata failed at {}", path.display()))?;
    let packages = metadata.packages.into_iter().map(|p| p.name).collect();
    Ok(WorkspaceInfo { packages })
}

pub fn scan_path(root: &Path) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();

    for entry in WalkDir::new(root) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }

        let content = std::fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        let ast: File = match syn::parse_file(&content) {
            Ok(ast) => ast,
            Err(_) => {
                findings.push(Finding::critical(
                    path.display().to_string().as_str(),
                    "parse_error",
                    "syn_parse_failed".to_string(),
                    1.0,
                ));
                continue;
            }
        };

        let mut symbols = SymbolTable::default();
        for item in &ast.items {
            if let Item::Use(u) = item {
                symbols.register_use(&u.tree);
            }
        }

        let mut visitor = NoStdVisitor {
            file: path.display().to_string(),
            symbols: &symbols,
            findings: Vec::new(),
        };
        visitor.visit_file(&ast);
        findings.extend(visitor.findings);
    }
    Ok(findings)
}

struct NoStdVisitor<'a> {
    file: String,
    symbols: &'a SymbolTable,
    findings: Vec<Finding>,
}

impl<'ast, 'a> Visit<'ast> for NoStdVisitor<'a> {
    fn visit_path(&mut self, path: &'ast SynPath) {
        let full = quote!(#path).to_string();
        let normalized = full.replace(' ', "");

        if normalized.starts_with("std::") || normalized == "std" {
            self.findings.push(Finding::critical(
                &self.file,
                "std_usage",
                normalized.clone(),
                0.98,
            ));
        }

        if normalized.contains("rand::") {
            self.findings.push(Finding::critical(
                &self.file,
                "random_usage",
                normalized.clone(),
                0.95,
            ));
        }

        if normalized.contains("SystemTime") {
            self.findings.push(Finding::critical(
                &self.file,
                "nondeterministic_time",
                normalized.clone(),
                0.95,
            ));
        }

        if let Some(first) = path.segments.first() {
            let head = first.ident.to_string();
            if let Some(resolved) = self.symbols.resolve(&head) {
                if resolved.starts_with("std::") {
                    self.findings.push(Finding::critical(
                        &self.file,
                        "std_alias_usage",
                        format!("{} -> {}", head, resolved),
                        0.93,
                    ));
                }
                if resolved.starts_with("rand::") {
                    self.findings.push(Finding::critical(
                        &self.file,
                        "rand_alias_usage",
                        format!("{} -> {}", head, resolved),
                        0.93,
                    ));
                }
            }
        }

        syn::visit::visit_path(self, path);
    }

    fn visit_expr_macro(&mut self, node: &'ast ExprMacro) {
        let name = node
            .mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        match name.as_str() {
            "println" => self.findings.push(Finding::high(
                &self.file,
                "println_macro",
                name,
                0.90,
            )),
            "format" => self.findings.push(Finding::high(
                &self.file,
                "format_macro",
                name,
                0.90,
            )),
            "dbg" => self
                .findings
                .push(Finding::medium(&self.file, "dbg_macro", name, 0.80)),
            "todo" => self
                .findings
                .push(Finding::medium(&self.file, "todo_macro", name, 0.85)),
            "unimplemented" => self.findings.push(Finding::medium(
                &self.file,
                "unimplemented_macro",
                name,
                0.85,
            )),
            _ => {}
        }
        syn::visit::visit_expr_macro(self, node);
    }

    fn visit_expr_lit(&mut self, node: &'ast ExprLit) {
        if let Lit::Float(f) = &node.lit {
            self.findings.push(Finding::critical(
                &self.file,
                "float_literal",
                f.to_string(),
                0.95,
            ));
        }
        syn::visit::visit_expr_lit(self, node);
    }

    fn visit_type(&mut self, node: &'ast Type) {
        if let Type::Path(tp) = node {
            if let Some(seg) = tp.path.segments.last() {
                let ty = seg.ident.to_string();
                if ty == "f32" || ty == "f64" {
                    self.findings.push(Finding::critical(
                        &self.file,
                        "float_type",
                        ty,
                        0.95,
                    ));
                } else if let Some(resolved) = self.symbols.resolve(&ty) {
                    if resolved.contains("f32") || resolved.contains("f64") {
                        self.findings.push(Finding::critical(
                            &self.file,
                            "float_alias_type",
                            format!("{} -> {}", ty, resolved),
                            0.90,
                        ));
                    }
                }
            }
        }
        syn::visit::visit_type(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if node.method == "powf" {
            self.findings.push(Finding::critical(
                &self.file,
                "powf_usage",
                "powf".to_string(),
                0.95,
            ));
        }
        syn::visit::visit_expr_method_call(self, node);
    }
}
