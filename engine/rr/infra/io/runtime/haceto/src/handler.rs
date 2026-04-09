//! Intent handler (stub) for RR intake.

use crate::intent::{IntentAction, IntentBundle};

pub struct IntentHandler;

impl IntentHandler {
    pub const fn new() -> Self {
        Self
    }

    pub fn dispatch(&self, bundle: IntentBundle<'_>) -> Result<&'static str, &'static str> {
        if bundle.target.starts_with("logic:") || bundle.target.starts_with("biz:") {
            return Err("DIRECT_LOGIC_EXECUTION_DENIED");
        }
        // TODO: AuthorityRegistrar + PreExecutionValidator integration
        match bundle.intent {
            IntentAction::ActivateSurface => self.trigger_rada_are(bundle),
            IntentAction::VerifyIdentity => Err("VERIFY_IDENTITY not implemented"),
        }
    }

    fn trigger_rada_are(&self, _bundle: IntentBundle<'_>) -> Result<&'static str, &'static str> {
        // TODO: IPC/Tube signal to Rada runtime
        Ok("Rada ARE activation requested")
    }
}
