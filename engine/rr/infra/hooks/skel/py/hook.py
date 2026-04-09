# Python Soul Hook — compile via Pyodide/wasmtime-py
# ABI: import host functions from engine_api (provided by WasmBridge linker)
import engine_api  # virtual module from Hacetime

def on_execute() -> int:
    """
    Entry point called by WasmBridge.
    Return: 0=Continue, 1=UpdatePayload, -1=Abort, -2=Rejected
    """
    try:
        ctx = engine_api.get_context()

        # Khook example: knowledge/soul processing
        if not ctx.get("payload"):
            return 0  # empty payload = Continue

        # Business logic here...

        return 0
    except Exception:
        return -1  # Abort on error
