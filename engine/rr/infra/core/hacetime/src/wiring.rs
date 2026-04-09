//! Wiring to HASI interfaces used by hacetime.

pub type HasiTimeSource = dyn crate::hasi_ext::moment::TimeSource;
pub type HasiResourceBase = dyn crate::hasi_ext::rb::ResourceBase;
pub type HasiTube = dyn crate::hasi_ext::tube::Tube;

pub trait HacetimeHasiBridge:
    crate::hasi_ext::moment::TimeSource
    + crate::hasi_ext::rb::ResourceBase
    + crate::hasi_ext::tube::Tube
{
}

impl<T> HacetimeHasiBridge for T where
    T: crate::hasi_ext::moment::TimeSource
        + crate::hasi_ext::rb::ResourceBase
        + crate::hasi_ext::tube::Tube
{
}
