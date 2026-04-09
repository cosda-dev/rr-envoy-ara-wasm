//! Example: ClaudeAtom implementing RoyalPartnerDNA (CRD-Sealed v2.0).
//! Shows MINIMAL partner code — no execution logic in trait impl.
//! Execution always goes: kernel_execute(dna, input, astc) → Apa

use rr_infra_dna::master_trait::{
    RoyalPartnerDNA, Payload, Output, DnaError,
    AstcProfile, IoSchema, HookPoint, IpoDescriptor, PegDescriptor,
};
use rr_infra_dna::authority::AuthorityLevel;

// ── Concrete types ────────────────────────────────────────────────────────────

pub struct ClaudePayload(pub &'static [u8]);
impl AsRef<[u8]> for ClaudePayload { fn as_ref(&self) -> &[u8] { self.0 } }
impl Payload for ClaudePayload {}

pub struct ClaudeOutput(pub &'static [u8]);
impl AsRef<[u8]> for ClaudeOutput { fn as_ref(&self) -> &[u8] { self.0 } }
impl Output for ClaudeOutput {}

#[derive(Debug)]
pub enum ClaudeError { ComputeFailed(&'static str) }
impl DnaError for ClaudeError {}

// ── ClaudeAtom ────────────────────────────────────────────────────────────────

pub struct ClaudeAtom;

impl RoyalPartnerDNA for ClaudeAtom {
    type In  = ClaudePayload;
    type Out = ClaudeOutput;
    type Err = ClaudeError;

    // B1: Identity
    fn dna_id(&self)    -> &'static str { "claude.atom.v1" }
    fn version(&self)   -> &'static str { "1.0.0" }
    fn owner_ao(&self)  -> &'static str { "ao.anthropic.claude" }

    // B2: Authority constraint — declared, NOT enforced here (Kernel does it)
    fn required_astc(&self) -> AstcProfile {
        AstcProfile {
            min_level:          AuthorityLevel::Partner, // L2_edge
            min_asc_weight_x100: 30,                    // 0.30
            tee_required:        false,
        }
    }
    fn required_authority(&self) -> AuthorityLevel { AuthorityLevel::Partner }

    // B3: RC binding — points to RC frame in SDM registry
    fn rc_frame_id(&self)     -> &'static str { "rc.claude.compute.v1" }
    fn ruleset_profile(&self) -> Option<&'static str> { Some("default") }

    // B4: IO schema hint for CAEM
    fn io_schema(&self) -> IoSchema {
        IoSchema {
            input_type:  "SIO.claude.compute_request",
            output_type: "SIO.claude.compute_result",
            max_input:   4096,
            max_output:  4096,
        }
    }

    // B5: Declare hooks (no logic, just declaration)
    fn hooks(&self) -> &'static [HookPoint] {
        &[HookPoint::PreExecute, HookPoint::PostExecute, HookPoint::OnError]
    }

    // B6: CAEM IPO
    fn ipo(&self) -> IpoDescriptor {
        IpoDescriptor {
            input_source:  "RAC",
            process_mode:  "RC_BOUND",
            output_target: "ALR",
        }
    }

    // B7: CAEM PEG
    fn peg(&self) -> PegDescriptor {
        PegDescriptor {
            ports:    &["RAC.A2A", "ABI.CKA"],
            executor: "NKC.ARE",
            gate:     self.required_astc(),
        }
    }

    // B8: Execute logic — CALLED BY RC ENGINE ONLY
    // Partner writes business logic here.
    // NO authority checks here — Kernel already validated ASTC.
    fn execute_logic(&self, input: &ClaudePayload) -> Result<ClaudeOutput, ClaudeError> {
        if input.as_ref().is_empty() {
            return Err(ClaudeError::ComputeFailed("empty input"));
        }
        // Claude's actual compute logic
        Ok(ClaudeOutput(b"claude_result"))
    }
}

// ── Correct usage ─────────────────────────────────────────────────────────────
//
// ❌ WRONG (never do this):
//   let result = atom.execute_logic(&input);
//
// ✅ CORRECT:
//   use rr_runtime::kernel_executor::{kernel_execute, Astc};
//   let astc = Astc { actor_id: 42, authority_level: 2, asc_weight_x100: 45, ... };
//   let apa  = kernel_execute(&atom, &input, &astc)?;
//   // → ASTC validated → DIM built → RC loaded → execute_logic called → APA minted
