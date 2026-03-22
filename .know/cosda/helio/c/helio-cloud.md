# Helio Cloud

## Intent
Helio Cloud is the canonical storage and state substrate of Cosda / Roda v2. It persists intent, execution snapshots, manifests, and sealed records for distributed actors.

## Core Definition
- EN: Helio is the durable memory, object, and snapshot layer for alliance execution.
- VI: Helio la tang luu tru ben vung, quan ly object, snapshot, va sealed record cho alliance execution.

## Responsibilities
- Persist actor envelopes, intent payloads, DIM snapshots, and AIL manifests.
- Provide immutable and mutable tiers: canon state, working state, and exchange state.
- Support local-first to cloud-sync replication for Hace Local and Comet Network.
- Expose storage ports to APE engines through PEG: `port -> execute -> gate`.

## Architectural Role
- Input: intent packages, artifacts, state deltas, evidence streams.
- Process: validate schema, seal object lineage, index ownership, store snapshots.
- Output: retrievable state, replayable snapshots, artifact bundles, audit proof.

## Interfaces
- `helio://canon/*` for sealed reference state.
- `helio://work/*` for mutable execution state.
- `helio://exchange/*` for federated or inter-alliance transfer.

## Relationship
- With Hace Local: sync target and checkpoint store.
- With Comet Network: replication and exchange endpoint.
- With Royda Reactor: source of governance evidence and execution history.
