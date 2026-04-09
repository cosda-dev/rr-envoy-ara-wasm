use crate::rac::{ApiDescriptor, RacMode, RacPolicy};

pub trait NetAdapter {
    fn rac_mode(&self) -> RacMode {
        RacMode::Local
    }

    fn allow_api(&self, rac: &dyn RacPolicy, api: &ApiDescriptor) -> bool {
        rac.allow_api(api)
    }
}
