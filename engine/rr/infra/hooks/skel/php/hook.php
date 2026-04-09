<?php
// PHP RcHook (Rule Contract) — compile via static-php-cli → .wasm
// ABI: host functions via FFI declarations

// Declare host function from WasmBridge env module
$ffi = FFI::cdef("uint32_t get_payload_len();", "env");

/**
 * on_execute — exported entry for WasmBridge
 * Return: 0=Continue, 1=UpdatePayload, -1=Abort, -2=Rejected
 */
function on_execute(): int {
    global $ffi;
    $len = $ffi->get_payload_len();

    if ($len > 512 * 1024) { // 512KB RC limit
        return -1; // Abort
    }

    // Rule contract logic here...

    return 0; // Continue
}
