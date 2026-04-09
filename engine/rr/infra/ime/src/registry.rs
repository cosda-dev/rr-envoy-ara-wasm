extern crate alloc;

use alloc::collections::BTreeMap;

use rr_infra_dna::ImeCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImeTarget {
    pub execution_node: &'static str,
    pub slot_id: u16,
    pub runtime_profile: &'static str,
}

#[derive(Default)]
pub struct ImeRegistry {
    routes: BTreeMap<ImeCode, ImeTarget>,
}

impl ImeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_defaults() -> Self {
        let mut registry = Self::new();

        // AS domain
        registry.bind(
            ImeCode::As,
            ImeTarget {
                execution_node: "rr://ime/as",
                slot_id: 110,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::I,
            ImeTarget {
                execution_node: "rr://ime/i",
                slot_id: 111,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::A,
            ImeTarget {
                execution_node: "rr://ime/a",
                slot_id: 112,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::E,
            ImeTarget {
                execution_node: "rr://ime/e",
                slot_id: 113,
                runtime_profile: "governed",
            },
        );

        // TI domain
        registry.bind(
            ImeCode::K,
            ImeTarget {
                execution_node: "rr://ime/k",
                slot_id: 210,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::Rc,
            ImeTarget {
                execution_node: "rr://ime/rc",
                slot_id: 211,
                runtime_profile: "governed",
            },
        );
        registry.bind(
            ImeCode::C,
            ImeTarget {
                execution_node: "rr://ime/c",
                slot_id: 212,
                runtime_profile: "edge",
            },
        );
        registry.bind(
            ImeCode::B,
            ImeTarget {
                execution_node: "rr://ime/b",
                slot_id: 213,
                runtime_profile: "edge",
            },
        );
        registry.bind(
            ImeCode::U,
            ImeTarget {
                execution_node: "rr://ime/u",
                slot_id: 214,
                runtime_profile: "governed",
            },
        );
        registry.bind(
            ImeCode::M,
            ImeTarget {
                execution_node: "rr://ime/m",
                slot_id: 215,
                runtime_profile: "governed",
            },
        );
        registry.bind(
            ImeCode::G,
            ImeTarget {
                execution_node: "rr://ime/g",
                slot_id: 216,
                runtime_profile: "governed",
            },
        );
        registry.bind(
            ImeCode::Io,
            ImeTarget {
                execution_node: "rr://ime/io",
                slot_id: 217,
                runtime_profile: "core",
            },
        );

        // PI domain
        registry.bind(
            ImeCode::R,
            ImeTarget {
                execution_node: "rr://ime/r",
                slot_id: 310,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::P,
            ImeTarget {
                execution_node: "rr://ime/p",
                slot_id: 311,
                runtime_profile: "edge",
            },
        );
        registry.bind(
            ImeCode::V,
            ImeTarget {
                execution_node: "rr://ime/v",
                slot_id: 312,
                runtime_profile: "edge",
            },
        );
        registry.bind(
            ImeCode::S,
            ImeTarget {
                execution_node: "rr://ime/s",
                slot_id: 313,
                runtime_profile: "core",
            },
        );
        registry.bind(
            ImeCode::F,
            ImeTarget {
                execution_node: "rr://ime/f",
                slot_id: 314,
                runtime_profile: "governed",
            },
        );

        registry
    }

    pub fn bind(&mut self, ime: ImeCode, target: ImeTarget) {
        self.routes.insert(ime, target);
    }

    pub fn resolve(&self, ime: ImeCode) -> Option<ImeTarget> {
        self.routes.get(&ime).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_resolves_known_ime() {
        let registry = ImeRegistry::with_defaults();
        let target = registry.resolve(ImeCode::Io).unwrap();
        assert_eq!(target.slot_id, 217);
    }
}
