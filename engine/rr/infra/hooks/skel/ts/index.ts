// TypeScript Surface Hook (Shook) — compile via QuickJS/Extism
// ABI: host functions declared as ambient (provided by WasmBridge)
declare function get_payload_len(): number;

/**
 * on_execute — exported entry point for WasmBridge
 * Return: 0=Continue, 1=UpdatePayload, -1=Abort, -2=Rejected
 * NOTE: Shook (surface) cannot abort core — return -1 is treated as Continue.
 */
export function on_execute(): number {
    const len = get_payload_len();

    if (len === 0) {
        return 1; // UpdatePayload with empty placeholder
    }

    // Surface/UI logic here...

    return 0; // Continue
}
