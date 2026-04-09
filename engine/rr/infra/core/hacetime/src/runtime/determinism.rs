//! Deterministic engine configuration.

use wasmtime::Engine;

pub fn configure_engine() -> Engine {
    let mut config = wasmtime::Config::new();
    config.consume_fuel(true);
    config.epoch_interruption(false);
    config.wasm_threads(false);
    config.wasm_simd(false);
    config.wasm_relaxed_simd(false);
    Engine::new(&config).expect("hacetime: engine config")
}
