use alloc::string::String;
use alloc::vec::Vec;

use crate::traits::bca::BcaAttestor;

use super::record::BcaRecord;

pub struct SimpleAttestor;

impl BcaAttestor for SimpleAttestor {
    type Input = (String, String);
    type Record = BcaRecord;
    type Error = ();

    fn attest(&self, input: Self::Input) -> Result<Self::Record, Self::Error> {
        let (snapshot_hash, merkle_root) = input;
        Ok(BcaRecord {
            snapshot_hash,
            merkle_root,
            timestamp: 0,
            executor: String::from("rr-core"),
            signature: Vec::new(),
        })
    }

    fn verify(&self, _record: &Self::Record) -> Result<bool, Self::Error> {
        Ok(true)
    }
}
