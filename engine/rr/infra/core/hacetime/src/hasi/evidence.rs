//! Evidence sink surface for HASI.

pub trait EvidenceSink {
    fn apa_log(&self, evidence: &[u8]);
}
