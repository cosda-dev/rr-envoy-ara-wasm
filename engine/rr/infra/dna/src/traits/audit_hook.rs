pub trait AuditHook<Event> {
    fn audit(&self, event: &Event);
}
