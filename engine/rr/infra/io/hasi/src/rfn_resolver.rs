//! rfn_resolver.rs — RFN Route Resolver
//!
//! Maps QPID hash → RfnRoute (canonical path under Canon 17 Mother Engines).
//!
//! RFN structure (hasi-router-overview.ail):
//!   ha:/e/rr/infra/rfn/<canon_me>/<module>/<feature>
//!
//! Canon 17 IME letters: a as c e f g i io k m p r rc s u v
//!
//! Registry: static table of (qpid_hash, RfnRoute) entries.
//! Hot path: O(1) linear scan on small static table (< 64 entries at RR core).
//! For large registries → replace with sorted binary search or hashbrown.


// ── RFN Route ─────────────────────────────────────────────────────────────────

/// Canonical RFN route — the resolved target for a dispatched packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RfnRoute {
    /// Canon Mother Engine letter (e.g. b"io", b"k\0", b"c\0")
    /// 2-byte fixed array; single-letter ME uses [letter, 0x00].
    pub canon_me: [u8; 2],
    /// Module name (short static label, e.g. "router", "scheduler")
    pub module: &'static str,
    /// Feature name (e.g. "dispatch", "tcp", "hasi")
    pub feature: &'static str,
    /// Execution strategy for this route.
    pub strategy: ExecutionStrategy,
}

impl RfnRoute {
    /// Construct a route under the `io` mother engine.
    pub const fn io(
        module: &'static str,
        feature: &'static str,
        strategy: ExecutionStrategy,
    ) -> Self {
        Self {
            canon_me: *b"io",
            module,
            feature,
            strategy,
        }
    }

    /// Construct a route under the `k` (kernel) mother engine.
    pub const fn k(
        module: &'static str,
        feature: &'static str,
        strategy: ExecutionStrategy,
    ) -> Self {
        Self {
            canon_me: [b'k', 0],
            module,
            feature,
            strategy,
        }
    }

    /// Construct a route under any single-letter ME.
    pub const fn me1(
        letter: u8,
        module: &'static str,
        feature: &'static str,
        strategy: ExecutionStrategy,
    ) -> Self {
        Self {
            canon_me: [letter, 0],
            module,
            feature,
            strategy,
        }
    }
}

// ── ExecutionStrategy ─────────────────────────────────────────────────────────

/// How the dispatcher should handle a resolved route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionStrategy {
    /// Execute directly on this node (local RFN feature atom).
    DirectAtom,
    /// Recurse into a sub-engine (Macro Engine call).
    RecursiveEngine,
    /// Forward out of this node via RAC (remote actor call).
    TeleportOut,
    /// IPO pass — route acknowledged but no executor registered yet.
    /// Packet is returned to caller with PASS status.
    IpoPass,
}

// ── Route registry entry ──────────────────────────────────────────────────────

/// Static registry entry: QPID hash → RfnRoute.
#[derive(Clone, Copy)]
pub struct RouteEntry {
    pub qpid_hash: u64,
    pub route: RfnRoute,
}

// ── Static route table (boot-time seeded) ────────────────────────────────────

/// Maximum entries in the static route table.
pub const MAX_ROUTES: usize = 64;

/// Static route table — initialized at boot from manifest.
///
/// Defaults to HASI self-routes + IpoPass entries for unregistered features.
/// Engine manifest loader will populate additional entries via `register()`.
pub struct RouteTable {
    entries: [Option<RouteEntry>; MAX_ROUTES],
    len: usize,
}

impl RouteTable {
    pub const fn new() -> Self {
        Self {
            entries: [None; MAX_ROUTES],
            len: 0,
        }
    }

    /// Register a (qpid_hash, route) entry.
    /// Silently drops if table is full (MAX_ROUTES exceeded).
    pub fn register(&mut self, qpid_hash: u64, route: RfnRoute) {
        if self.len < MAX_ROUTES {
            self.entries[self.len] = Some(RouteEntry { qpid_hash, route });
            self.len += 1;
        }
    }

    /// Look up a QPID hash → RfnRoute.
    /// Falls back to `IpoPass` route if not found.
    pub fn resolve(&self, qpid_hash: u64) -> RfnRoute {
        for entry in &self.entries[..self.len] {
            if let Some(e) = entry {
                if e.qpid_hash == qpid_hash {
                    return e.route;
                }
            }
        }
        // Default: IPO pass — unknown route, forward to caller
        RFN_ROUTE_IPO_PASS
    }
}

/// Default IPO pass route — returned for unregistered QPID hashes.
pub const RFN_ROUTE_IPO_PASS: RfnRoute = RfnRoute {
    canon_me: [b'i', b'o'],
    module: "pass",
    feature: "ipo_pass",
    strategy: ExecutionStrategy::IpoPass,
};

// ── RfnResolver — pipeline stage ─────────────────────────────────────────────

/// RfnResolver — resolves a QPID hash from the packet to an RfnRoute.
///
/// Runs after ACE + HKCS gates.
/// Annotates the PipelinePacket with the resolved route before dispatch.
pub struct RfnResolver {
    pub table: RouteTable,
}

impl RfnResolver {
    pub const fn new() -> Self {
        Self {
            table: RouteTable::new(),
        }
    }

    /// Resolve the QPID hash in a packet to an RfnRoute.
    /// Returns a clone of the packet with `route` field populated.
    pub fn resolve<'a>(
        &self,
        mut packet: crate::ipo::PipelinePacket<'a>,
    ) -> crate::ipo::PipelinePacket<'a> {
        // QPID hash extraction:
        // For now, derive from actor_id XOR nonce lower 64b (compact, no alloc).
        // Full QPID resolution pending QPID engine integration.
        let qpid_hash = packet.actor_id ^ (packet.nonce as u64);
        packet.route = Some(self.table.resolve(qpid_hash));
        packet
    }
}