use rr_infra_dag_core::hash::hash_bytes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeSlot {
    pub slot_id: [u8; 32],
    pub commitment: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbientStatement {
    pub heart_rate_min: u16,
    pub heart_rate_max: u16,
    pub stress_max: u8,
}

impl ZeSlot {
    pub fn from_ambient(heart_rate: u16, gps_q16: (i32, i32), stress: u8) -> Self {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&heart_rate.to_le_bytes());
        bytes.extend_from_slice(&gps_q16.0.to_le_bytes());
        bytes.extend_from_slice(&gps_q16.1.to_le_bytes());
        bytes.push(stress);
        Self {
            slot_id: ze_slot_d1a(),
            commitment: hash_bytes(&bytes),
        }
    }
}

pub fn ze_slot_d1a() -> [u8; 32] {
    let mut id = [0u8; 32];
    id[0] = 0xD1;
    id[1] = 0x0A;
    id
}

