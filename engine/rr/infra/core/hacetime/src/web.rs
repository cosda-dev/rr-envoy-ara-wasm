//! Web binding: SharedArrayBuffer-backed RMB (no extension required).
//!
//! This module exposes a Shared RMB buffer hosted in wasm linear memory.
//! With COOP/COEP and Wasm threads enabled, JS can access the same memory via
//! `wasm_bindgen::memory()` and a `SharedArrayBuffer` view.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use alloc::vec;
use alloc::vec::Vec;
use spin::Mutex;
use wasm_bindgen::prelude::*;

const HEADER_SIZE: usize = 32;
const OFF_VERSION: usize = 0;
const OFF_EPOCH: usize = 8;
const OFF_WRITE_FLAG: usize = 16;
const OFF_NODE_COUNT: usize = 20;
const OFF_EDGE_COUNT: usize = 24;

struct SharedRmb {
    buf: Vec<u8>,
    epoch: AtomicU64,
    write_flag: AtomicU32,
    node_count: u32,
    edge_count: u32,
}

impl SharedRmb {
    fn new(size_bytes: usize, node_count: u32, edge_count: u32) -> Self {
        let size = size_bytes.max(HEADER_SIZE);
        let mut buf = vec![0u8; size];
        let epoch = AtomicU64::new(1);
        let write_flag = AtomicU32::new(0);
        let mut out = Self {
            buf,
            epoch,
            write_flag,
            node_count,
            edge_count,
        };
        out.sync_header();
        out
    }

    fn sync_header(&mut self) {
        write_u32(&mut self.buf, OFF_VERSION, 1);
        write_u64(&mut self.buf, OFF_EPOCH, self.epoch.load(Ordering::Relaxed));
        write_u32(
            &mut self.buf,
            OFF_WRITE_FLAG,
            self.write_flag.load(Ordering::Relaxed),
        );
        write_u32(&mut self.buf, OFF_NODE_COUNT, self.node_count);
        write_u32(&mut self.buf, OFF_EDGE_COUNT, self.edge_count);
    }

    fn bump_epoch(&self) -> u64 {
        self.epoch.fetch_add(1, Ordering::AcqRel)
    }

    fn set_write_flag(&self, flag: u32) {
        self.write_flag.store(flag, Ordering::Release);
    }
}

static RMB: Mutex<Option<SharedRmb>> = Mutex::new(None);

#[wasm_bindgen]
pub fn init_shared_rmb(size_bytes: usize, node_count: u32, edge_count: u32) -> u32 {
    let mut guard = RMB.lock();
    *guard = Some(SharedRmb::new(size_bytes, node_count, edge_count));
    shared_rmb_ptr()
}

#[wasm_bindgen]
pub fn shared_rmb_ptr() -> u32 {
    let guard = RMB.lock();
    match guard.as_ref() {
        Some(rmb) => rmb.buf.as_ptr() as u32,
        None => 0,
    }
}

#[wasm_bindgen]
pub fn shared_rmb_len() -> usize {
    let guard = RMB.lock();
    match guard.as_ref() {
        Some(rmb) => rmb.buf.len(),
        None => 0,
    }
}

#[wasm_bindgen]
pub fn shared_rmb_epoch() -> u64 {
    let guard = RMB.lock();
    match guard.as_ref() {
        Some(rmb) => rmb.epoch.load(Ordering::Acquire),
        None => 0,
    }
}

#[wasm_bindgen]
pub fn shared_rmb_begin_write() {
    let mut guard = RMB.lock();
    if let Some(rmb) = guard.as_mut() {
        rmb.set_write_flag(1);
        write_u32(&mut rmb.buf, OFF_WRITE_FLAG, 1);
    }
}

#[wasm_bindgen]
pub fn shared_rmb_end_write() {
    let mut guard = RMB.lock();
    if let Some(rmb) = guard.as_mut() {
        let epoch = rmb.bump_epoch();
        rmb.set_write_flag(0);
        write_u64(&mut rmb.buf, OFF_EPOCH, epoch);
        write_u32(&mut rmb.buf, OFF_WRITE_FLAG, 0);
    }
}

#[wasm_bindgen]
pub fn shared_rmb_sync_header() {
    let mut guard = RMB.lock();
    if let Some(rmb) = guard.as_mut() {
        rmb.sync_header();
    }
}

fn write_u32(buf: &mut [u8], offset: usize, value: u32) {
    let bytes = value.to_le_bytes();
    buf[offset..offset + 4].copy_from_slice(&bytes);
}

fn write_u64(buf: &mut [u8], offset: usize, value: u64) {
    let bytes = value.to_le_bytes();
    buf[offset..offset + 8].copy_from_slice(&bytes);
}
