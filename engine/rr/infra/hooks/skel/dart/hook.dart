// Dart Surface Hook (Shook) — compile via dart compile wasm
// ABI: host functions via @Native FFI annotations

import 'dart:ffi';

@Native<Int32 Function()>(symbol: 'get_payload_len', isLeaf: true)
external int getPayloadLen();

/// on_execute — exported entry for WasmBridge
/// Return: 0=Continue, 1=UpdatePayload, -1=Abort, -2=Rejected
@pragma('dart2wasm:export', 'on_execute')
int onExecute() {
  final len = getPayloadLen();

  if (len < 0) return -2; // Rejected

  // Dart surface logic here...

  return 0; // Continue
}
