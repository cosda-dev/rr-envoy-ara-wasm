# Feature Entity Hash

## Intent
FEH is the canonical feature identity hash that binds input, RFN, and output into one deterministic execution fingerprint.

## Core Definition
- EN: FEH means Feature Entity Hash and follows the user-provided formula `hash(input, RFN, output)`.
- VI-85: FEH la bam dinh danh feature, duoc tinh theo cong thuc `hash(input, RFN, output)` de tao dau van tay thi hanh.

## Runtime Role
- Provides deterministic execution fingerprint.
- Supports audit, cache, replay, and trace.
- Couples feature identity with concrete input/output realization.

## Semantics
- Same RFN with different input yields different FEH.
- Same input and RFN with different output indicates execution drift, version drift, or nondeterminism.
