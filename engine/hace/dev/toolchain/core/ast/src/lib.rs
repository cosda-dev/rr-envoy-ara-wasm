use anyhow::{Context, Result};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use syn::{File, ImplItem, Item, ItemImpl, ItemStruct};
use walkdir::WalkDir;

const REQUIRED_TRAITS: &[&str] = &[
    "EngineIPO",
    "EnginePEG",
    "RequiresDIM",
    "RequiresRuleset",
    "RequiresAuthority",
    "ProducesEvidence",
    "ProducesALR",
    "EngineContract",
];

#[derive(Default, Debug, Clone, Serialize)]
pub struct EngineAst {
    pub name: String,
    pub traits: Vec<String>,
    pub methods: Vec<String>,
    pub source_file: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngineReport {
    pub name: String,
    pub source_file: PathBuf,
    pub missing_traits: Vec<String>,
    pub compliant: bool,
    pub fake_impl: bool,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub total: usize,
    pub compliant: usize,
    pub compliance: f64,
    pub has_fake_impl: bool,
}

pub fn parse_file(path: &Path) -> Result<File> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let ast = syn::parse_file(&content)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    Ok(ast)
}

pub fn extract_engine(ast: &File, source_file: PathBuf) -> Option<EngineAst> {
    let mut engine = EngineAst {
        source_file,
        ..EngineAst::default()
    };

    for item in &ast.items {
        match item {
            Item::Struct(ItemStruct { ident, .. }) => {
                if engine.name.is_empty() {
                    engine.name = ident.to_string();
                }
            }
            Item::Impl(ItemImpl { trait_, items, .. }) => {
                if let Some((_, path, _)) = trait_ {
                    if let Some(seg) = path.segments.last() {
                        engine.traits.push(seg.ident.to_string());
                    }
                    for it in items {
                        if let ImplItem::Fn(f) = it {
                            engine.methods.push(f.sig.ident.to_string());
                        }
                    }
                }
            }
            _ => {}
        }
    }

    if engine.name.is_empty() {
        None
    } else {
        Some(engine)
    }
}

pub fn detect_fake_impl(ast: &File) -> bool {
    let content = quote::quote!(#ast).to_string();
    content.contains("todo !")
        || content.contains("unimplemented !")
        || content.contains("panic !")
}

pub fn validate_engine(engine: &EngineAst, fake_impl: bool) -> EngineReport {
    let mut missing = Vec::new();
    for required in REQUIRED_TRAITS {
        if !engine.traits.iter().any(|t| t == required) {
            missing.push((*required).to_string());
        }
    }
    let score = ((REQUIRED_TRAITS.len() - missing.len()) as f64 / REQUIRED_TRAITS.len() as f64) * 100.0;
    let compliant = missing.is_empty() && !fake_impl;
    EngineReport {
        name: engine.name.clone(),
        source_file: engine.source_file.clone(),
        missing_traits: missing,
        compliant,
        fake_impl,
        score,
    }
}

pub fn scan_engines(root: &Path) -> Result<Vec<EngineReport>> {
    let mut reports = Vec::new();
    for entry in WalkDir::new(root) {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let ast = match parse_file(path) {
            Ok(ast) => ast,
            Err(_) => {
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("parse_error")
                    .to_string();
                reports.push(EngineReport {
                    name,
                    source_file: path.to_path_buf(),
                    missing_traits: REQUIRED_TRAITS.iter().map(|s| (*s).to_string()).collect(),
                    compliant: false,
                    fake_impl: true,
                    score: 0.0,
                });
                continue;
            }
        };
        if let Some(engine) = extract_engine(&ast, path.to_path_buf()) {
            let fake = detect_fake_impl(&ast);
            reports.push(validate_engine(&engine, fake));
        }
    }
    Ok(reports)
}

pub fn summarize(reports: &[EngineReport]) -> Summary {
    let total = reports.len();
    let compliant = reports.iter().filter(|r| r.compliant).count();
    let has_fake_impl = reports.iter().any(|r| r.fake_impl);
    let compliance = if total == 0 {
        0.0
    } else {
        (compliant as f64 / total as f64) * 100.0
    };
    Summary {
        total,
        compliant,
        compliance,
        has_fake_impl,
    }
}

pub fn required_traits() -> &'static [&'static str] {
    REQUIRED_TRAITS
}
