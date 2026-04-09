//! Store helper for execution context.

use wasmtime::Store;

use crate::types::context::ExecutionContext;

pub fn new_store(engine: &wasmtime::Engine, ctx: ExecutionContext) -> Store<ExecutionContext> {
    Store::new(engine, ctx)
}
