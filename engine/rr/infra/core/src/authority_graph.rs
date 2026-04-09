//! Authority Graph + ARA enforcement (Era 5).

use crate::traits::arm::{Action, ArmManager, AuthorityVerdict};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuthorityId {
    RenaLegal,
    CosdaMnc,
    CosdaNetwork,
    RosaDevice,
}

impl AuthorityId {
    pub const COUNT: usize = 4;

    pub const fn idx(self) -> usize {
        match self {
            Self::RenaLegal => 0,
            Self::CosdaMnc => 1,
            Self::CosdaNetwork => 2,
            Self::RosaDevice => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthorityGraph {
    parents: [Option<AuthorityId>; AuthorityId::COUNT],
}

impl AuthorityGraph {
    pub const fn default_graph() -> Self {
        Self {
            parents: [
                None,
                Some(AuthorityId::RenaLegal),
                Some(AuthorityId::CosdaMnc),
                Some(AuthorityId::CosdaNetwork),
            ],
        }
    }

    pub fn is_ancestor(&self, ancestor: AuthorityId, node: AuthorityId) -> bool {
        let mut current = Some(node);
        while let Some(id) = current {
            if id == ancestor {
                return true;
            }
            current = self.parents[id.idx()];
        }
        false
    }

    pub fn validate_chain(&self, ctx: &AuthorityContext, leaf: AuthorityId) -> bool {
        let mut current = Some(leaf);
        while let Some(id) = current {
            if !ctx.has(id) {
                return false;
            }
            current = self.parents[id.idx()];
        }
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthorityContext {
    present: [bool; AuthorityId::COUNT],
}

impl AuthorityContext {
    pub const fn empty() -> Self {
        Self {
            present: [false; AuthorityId::COUNT],
        }
    }

    pub const fn with(id: AuthorityId) -> Self {
        let mut ctx = Self::empty();
        ctx.present[id.idx()] = true;
        ctx
    }

    pub fn grant(&mut self, id: AuthorityId) {
        self.present[id.idx()] = true;
    }

    pub fn has(&self, id: AuthorityId) -> bool {
        self.present[id.idx()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AraAction {
    Owner = 1,
    Operate = 2,
    Connect = 3,
    Read = 4,
    View = 5,
    Update = 6,
    Teleport = 7,
    Trade = 8,
    Transfer = 9,
    Copyright = 10,
}

impl AraAction {
    pub const fn bit(self) -> u16 {
        1u16 << ((self as u16) - 1)
    }

    pub const fn from_action(action: Action) -> Option<Self> {
        match action.0 {
            1 => Some(Self::Owner),
            2 => Some(Self::Operate),
            3 => Some(Self::Connect),
            4 => Some(Self::Read),
            5 => Some(Self::View),
            6 => Some(Self::Update),
            7 => Some(Self::Teleport),
            8 => Some(Self::Trade),
            9 => Some(Self::Transfer),
            10 => Some(Self::Copyright),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AraPolicy {
    allowed_mask: u16,
    pub min_authority: AuthorityId,
}

impl AraPolicy {
    pub const fn new(allowed: u16, min_authority: AuthorityId) -> Self {
        Self {
            allowed_mask: allowed,
            min_authority,
        }
    }

    pub const fn allows(&self, action: AraAction) -> bool {
        (self.allowed_mask & action.bit()) != 0
    }
}

pub const VERDICT_ALLOW: AuthorityVerdict = AuthorityVerdict(1);
pub const VERDICT_DENY: AuthorityVerdict = AuthorityVerdict(0);

pub trait AraContextProvider {
    fn current_context(&self) -> AuthorityContext;
    fn policy_for(&self, action: AraAction) -> AraPolicy;
}

pub struct AuthorityEnforcer<P> {
    graph: AuthorityGraph,
    provider: P,
}

impl<P> AuthorityEnforcer<P>
where
    P: AraContextProvider,
{
    pub const fn new(provider: P) -> Self {
        Self {
            graph: AuthorityGraph::default_graph(),
            provider,
        }
    }

    pub const fn with_graph(provider: P, graph: AuthorityGraph) -> Self {
        Self { graph, provider }
    }

    pub fn check_ara(&self, action: AraAction) -> AuthorityVerdict {
        let ctx = self.provider.current_context();
        let policy = self.provider.policy_for(action);

        if !policy.allows(action) {
            return VERDICT_DENY;
        }

        if !self.graph.validate_chain(&ctx, policy.min_authority) {
            return VERDICT_DENY;
        }

        VERDICT_ALLOW
    }
}

impl<P> ArmManager for AuthorityEnforcer<P>
where
    P: AraContextProvider,
{
    fn authorize(&self, action: Action) -> AuthorityVerdict {
        let ara = match AraAction::from_action(action) {
            Some(value) => value,
            None => return VERDICT_DENY,
        };
        self.check_ara(ara)
    }
}
