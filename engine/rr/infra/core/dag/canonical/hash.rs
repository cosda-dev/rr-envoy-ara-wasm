use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn hash_value(v: &Value) -> String {
    let bytes = serde_json::to_vec(v).expect("hash_value: serialize failed");
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}
