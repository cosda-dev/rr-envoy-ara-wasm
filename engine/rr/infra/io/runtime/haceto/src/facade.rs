//! Execution facade tying intent handling, scheduling, and authority registration.

use crate::{authority, handler, intent, scheduler};

/// Accessor for intent handling capability.
pub trait HasIntentHandler {
    fn intent_handler(&self) -> &handler::IntentHandler;
}

/// Execution facade tying intent handling, scheduling, and authority registration.
pub trait ExecutionFacade:
    HasIntentHandler + scheduler::Scheduler + authority::AuthorityRegistrar
{
    fn execute_intent(
        &self,
        bundle: intent::IntentBundle<'_>,
    ) -> Result<&'static str, &'static str> {
        self.intent_handler().dispatch(bundle)
    }
}

impl<T> ExecutionFacade for T where
    T: HasIntentHandler + scheduler::Scheduler + authority::AuthorityRegistrar
{
}
