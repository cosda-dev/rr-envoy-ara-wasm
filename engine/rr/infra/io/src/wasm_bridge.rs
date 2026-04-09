use crate::bridge::BridgeAdapter;
use crate::rac::BridgeDescriptor;

pub struct WasmBridge;

impl BridgeAdapter for WasmBridge {
    fn descriptor(&self) -> BridgeDescriptor {
        BridgeDescriptor {
            name: "wasm-bridge",
            protocol: "wasm",
        }
    }
}
