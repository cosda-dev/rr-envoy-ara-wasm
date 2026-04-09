pub trait AuthHook<AuthCtx> {
    fn authorize(&self, ctx: &AuthCtx) -> bool;
}
