use std::collections::HashMap;

use syn::UseTree;

#[derive(Default, Debug, Clone)]
pub struct SymbolTable {
    imports: HashMap<String, String>,
}

impl SymbolTable {
    pub fn register_use(&mut self, tree: &UseTree) {
        self.register_with_prefix(String::new(), tree);
    }

    pub fn resolve(&self, ident: &str) -> Option<&String> {
        self.imports.get(ident)
    }

    fn register_with_prefix(&mut self, prefix: String, tree: &UseTree) {
        match tree {
            UseTree::Path(p) => {
                let next = if prefix.is_empty() {
                    p.ident.to_string()
                } else {
                    format!("{}::{}", prefix, p.ident)
                };
                self.register_with_prefix(next, &p.tree);
            }
            UseTree::Name(n) => {
                let full = if prefix.is_empty() {
                    n.ident.to_string()
                } else {
                    format!("{}::{}", prefix, n.ident)
                };
                self.imports.insert(n.ident.to_string(), full);
            }
            UseTree::Rename(r) => {
                let full = if prefix.is_empty() {
                    r.ident.to_string()
                } else {
                    format!("{}::{}", prefix, r.ident)
                };
                self.imports.insert(r.rename.to_string(), full);
            }
            UseTree::Group(g) => {
                for item in &g.items {
                    self.register_with_prefix(prefix.clone(), item);
                }
            }
            UseTree::Glob(_) => {}
        }
    }
}
