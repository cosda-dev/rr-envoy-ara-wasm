use crate::kernel::{AuthorizedAction, KernelEvent};

pub trait Nkc {
    fn admit(&mut self, event: KernelEvent) -> AuthorizedAction;
}
