#![no_std]

use wasm_runtime_layer::Engine as WasmRuntimeLayerEngine;
use wasmi_runtime_layer::Engine as WasmiEngine;

#[allow(dead_code)]
fn require_send_sync<T: Send + Sync>() {}

#[allow(dead_code)]
fn verify_engine_is_send_sync() {
    require_send_sync::<WasmRuntimeLayerEngine<WasmiEngine>>();
}
