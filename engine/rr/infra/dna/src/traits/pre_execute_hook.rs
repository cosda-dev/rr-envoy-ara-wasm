pub trait PreExecuteHook<Ctx> {
    fn pre_execute(&self, ctx: &Ctx);
}
