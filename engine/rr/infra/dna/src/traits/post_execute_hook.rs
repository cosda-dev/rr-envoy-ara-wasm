//! post_execute_hook.rs — D06 fix: correct generic + Result type
//! Original bug: lowercase 'r' generic param + bare `Result` (ambiguous)
pub trait PostExecuteHook<R> {
    fn post_execute(&self, result: &R);
}
