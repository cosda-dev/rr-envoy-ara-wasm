use crate::cka::ExecutionEnvelope;
use crate::kernel::AuthorizedAction;

pub trait Ckc {
    fn create_envelope(
        &mut self,
        action: AuthorizedAction,
        adapter: &dyn crate::cka::CkaAdapter,
    ) -> ExecutionEnvelope;
}
