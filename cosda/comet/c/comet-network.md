# Comet Network

## Intent
Comet Network is the canonical alliance transport and synchronization layer. It carries actor intent, execution packets, manifest exchange, and federated state movement between local and cloud runtimes.

## Core Definition
- EN: Comet is the network fabric for Cosda runtime packets and cross-node coordination.
- VI: Comet la lop network fabric cho runtime packet va dieu phoi lien nut cua Cosda.

## Responsibilities
- Route RAC-style packets, actor envelopes, and AIL bundles.
- Support federation, replication, broadcast, and selective delivery.
- Provide transport guarantees for canon sync, work sync, and evidence sync.
- Bind network identity to AID, RID, and alliance scopes.

## Operational Model
- Input: packetized intent, signed manifests, state references.
- Process: route, validate destination, enforce gate rules, relay or replicate.
- Output: delivered packets, synchronized state, delivery proofs.

## Architectural Notes
- Comet is transport, not governance.
- Royda can gate or authorize flows; Comet executes allowed transfer.
- Helio stores replicated result; Hace Local emits and consumes edge traffic.
