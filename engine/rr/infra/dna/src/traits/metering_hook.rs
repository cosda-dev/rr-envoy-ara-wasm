pub trait MeteringHook<Meter> {
    fn metering(&self, meter: &Meter);
}
