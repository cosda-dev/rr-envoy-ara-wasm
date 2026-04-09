//! HACETIME → HASI bindings (host functions).

use core::sync::atomic::{AtomicU64, Ordering};

pub mod authority;
pub mod dim;
pub mod evidence;
pub mod rac;

static LOGICAL_TICK: AtomicU64 = AtomicU64::new(1);

#[inline]
fn next_logical_tick() -> i64 {
    let tick = LOGICAL_TICK.fetch_add(1, Ordering::Relaxed);
    if tick > i64::MAX as u64 {
        i64::MAX
    } else {
        tick as i64
    }
}

#[cfg(feature = "std")]
pub fn register_hasi(
    linker: &mut wasmtime::Linker<crate::types::context::ExecutionContext>,
) -> anyhow::Result<()> {
    use wasmtime::{Caller, Extern};

    linker.func_wrap(
        "hasi",
        "payload_read",
        |mut caller: Caller<'_, crate::types::context::ExecutionContext>,
         ptr: i32,
         len: i32|
         -> i32 {
            let payload = caller.data().payload.clone();
            let write_len = core::cmp::min(payload.len(), len.max(0) as usize);
            let memory = match caller.get_export("memory") {
                Some(Extern::Memory(mem)) => mem,
                _ => return 0,
            };

            if memory
                .write(&mut caller, ptr as usize, &payload[..write_len])
                .is_err()
            {
                return 0;
            }

            write_len as i32
        },
    )?;

    linker.func_wrap(
        "hasi",
        "tick_get",
        |mut caller: Caller<'_, crate::types::context::ExecutionContext>| -> i64 {
            let tick = next_logical_tick();
            caller.data_mut().next_tick();
            tick
        },
    )?;

    linker.func_wrap(
        "hasi",
        "authority_query",
        |caller: Caller<'_, crate::types::context::ExecutionContext>, idx: i32| -> f32 {
            let ctx = caller.data();
            let index = if idx < 0 { 0 } else { idx as usize };
            ctx.asc.get(index).copied().unwrap_or(0.0)
        },
    )?;

    linker.func_wrap(
        "hasi",
        "energy_remaining",
        |caller: Caller<'_, crate::types::context::ExecutionContext>| -> i64 {
            let remaining = caller.data().remaining_fuel();
            if remaining > i64::MAX as u64 {
                i64::MAX
            } else {
                remaining as i64
            }
        },
    )?;

    linker.func_wrap(
        "hasi",
        "energy_burn",
        |mut caller: Caller<'_, crate::types::context::ExecutionContext>, amount: i64| -> i32 {
            if amount <= 0 {
                return 1;
            }
            if caller.data_mut().burn_fuel(amount as u64) {
                1
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        "hasi_artifact",
        "emit",
        |mut caller: Caller<'_, crate::types::context::ExecutionContext>, ptr: i32, len: i32| {
            if len <= 0 || ptr < 0 {
                return;
            }
            let memory = match caller.get_export("memory") {
                Some(Extern::Memory(mem)) => mem,
                _ => return,
            };
            let mut buf = vec![0u8; len as usize];
            if memory.read(&mut caller, ptr as usize, &mut buf).is_ok() {
                caller.data_mut().push_artifact(buf);
            }
        },
    )?;

    Ok(())
}
