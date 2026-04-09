//! global_hook_registry.rs — T47/T48/T49: Global Hook Registry
//! Persistence: SDM flatbase → global-hook-registry.sdb
//!
//! T47: Schema + put/get manifest entries
//! T48: load_all() — sync HrhManager from DB on startup
//! T49: verify_fah() gate — only load if hash matches file on disk
//!
//! Architecture:
//!   GlobalHookRegistry wraps Flatbase<FileBackend>
//!   Key:   hook_id (u64 LE bytes)
//!   Value: HookManifestEntry::encode() → 333 bytes
//!
//! FIX: read buffer 64KB — increase to configurable size in P5.
//! FIX: FAH verification uses StubHash (djb2) — replace with BLAKE3 in P5.
extern crate alloc;

use alloc::vec::Vec;

use sdm_flatbase::{Flatbase, FlatbaseError};
use sdm_file_core::backend::FileBackend;
use super::hook_manifest::{HookManifestEntry, SealStatus};

// Registry file name (canonical)
pub const REGISTRY_PATH: &str = "global-hook-registry.sdb";

// ── Error ────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError {
    Storage(FlatbaseError),
    ManifestCorrupt,
    FahMismatch,           // T49: FAH verification failed
    SealRevoked,           // Attempt to load revoked hook
    NotFound,
}

impl From<FlatbaseError> for RegistryError {
    fn from(e: FlatbaseError) -> Self { RegistryError::Storage(e) }
}

// ── GlobalHookRegistry ───────────────────────────────────────────────
pub struct GlobalHookRegistry<'b, B: FileBackend> {
    db: Flatbase<'b, B>,
}

impl<'b, B: FileBackend> GlobalHookRegistry<'b, B> {
    pub fn new(backend: &'b B) -> Self {
        Self { db: Flatbase::new(backend, REGISTRY_PATH) }
    }

    // ── T47: Put manifest entry ─────────────────────────────────────
    pub fn put(&self, entry: &HookManifestEntry) -> Result<(), RegistryError> {
        let key = HookManifestEntry::key_bytes(entry.hook_id);
        let val = entry.encode();
        self.db.put(&key, &val).map_err(Into::into)
    }

    // ── T47: Get manifest entry by hook_id ──────────────────────────
    pub fn get(&self, hook_id: u64) -> Result<Option<HookManifestEntry>, RegistryError> {
        let key = HookManifestEntry::key_bytes(hook_id);
        let mut val_buf = Vec::new();
        let found = self.db.get(&key, &mut val_buf)?;
        if !found || val_buf.is_empty() {
            return Ok(None);
        }
        // Tombstone: empty value = deleted
        if val_buf.len() == 0 { return Ok(None); }
        let entry = HookManifestEntry::decode(&val_buf)
            .ok_or(RegistryError::ManifestCorrupt)?;
        Ok(Some(entry))
    }

    // ── T48: Load all sealed entries (startup sync) ─────────────────
    /// Returns Vec of all non-revoked, non-tombstone manifests.
    /// Called by HrhManager::load_from_registry() on RR startup.
    pub fn load_all(&self) -> Result<Vec<HookManifestEntry>, RegistryError> {
        let mut file_buf = alloc::vec![0u8; 64 * 1024]; // FIX: configurable
        let n = match self.db.backend_read(&mut file_buf) {
            Ok(n)  => n,
            Err(e) => return Err(RegistryError::Storage(FlatbaseError::Io(e))),
        };

        let data = &file_buf[..n];
        let mut results = Vec::new();
        let mut pos = 0usize;

        // Scan all records, last-write-wins per hook_id
        use alloc::collections::BTreeMap;
        let mut latest: BTreeMap<u64, HookManifestEntry> = BTreeMap::new();

        while pos + 8 <= data.len() {
            // Flatbase header: MAGIC(2) + key_len(2) + val_len(4)
            if &data[pos..pos+2] != &[0xFB, 0x01] { break; }
            let key_len = u16::from_le_bytes([data[pos+2], data[pos+3]]) as usize;
            let val_len = u32::from_le_bytes([
                data[pos+4], data[pos+5], data[pos+6], data[pos+7]
            ]) as usize;
            let key_start = pos + 8;
            let val_start = key_start + key_len;
            let val_end   = val_start + val_len;
            if val_end > data.len() { break; }

            if key_len == 8 && val_len == HookManifestEntry::ENCODED_LEN {
                let hook_id = u64::from_le_bytes(
                    data[key_start..key_start+8].try_into().unwrap_or([0u8;8])
                );
                if let Some(entry) = HookManifestEntry::decode(&data[val_start..val_end]) {
                    latest.insert(hook_id, entry);
                }
            }
            // tombstone: val_len == 0 → remove from map
            if val_len == 0 && key_len == 8 {
                let hook_id = u64::from_le_bytes(
                    data[key_start..key_start+8].try_into().unwrap_or([0u8;8])
                );
                latest.remove(&hook_id);
            }

            pos = val_end;
        }

        // Filter: only Sealed + TestOnly (skip Revoked)
        for (_, entry) in latest {
            match entry.seal_status {
                SealStatus::Revoked => {} // skip revoked
                _ => results.push(entry),
            }
        }

        Ok(results)
    }

    // ── T49: FAH Verification Gate ──────────────────────────────────
    /// Verify that the file at entry.load_path has matching FAH.
    /// FIX: Uses StubHash (djb2) — replace with BLAKE3 in P5/T17.
    pub fn verify_fah<FB: FileBackend>(
        &self,
        entry: &HookManifestEntry,
        file_backend: &FB,
    ) -> Result<(), RegistryError> {
        // Skip verification for TestOnly stubs (all-zero FAH)
        if entry.seal_status == SealStatus::TestOnly {
            return Ok(());
        }
        if entry.seal_status == SealStatus::Revoked {
            return Err(RegistryError::SealRevoked);
        }

        let path_bytes = &entry.load_path[..entry.load_path_len as usize];
        let path_str = core::str::from_utf8(path_bytes)
            .map_err(|_| RegistryError::ManifestCorrupt)?;

        // Read file bytes
        let mut file_buf = alloc::vec![0u8; 4 * 1024 * 1024]; // 4MB max
        let n = file_backend.read(path_str, &mut file_buf)
            .map_err(|e| RegistryError::Storage(FlatbaseError::Io(e)))?;

        // FIX: STUB_NOT_FOR_PRODUCTION — djb2 hash, not BLAKE3
        let computed_hash = stub_hash_bytes(&file_buf[..n]);

        // Compare first 4 bytes (djb2 is u32, FAH is [u8;32])
        let expected = u32::from_le_bytes([
            entry.fah_hash[0], entry.fah_hash[1],
            entry.fah_hash[2], entry.fah_hash[3],
        ]);

        // If FAH is all-zero → unsigned, skip check
        if entry.fah_hash == [0u8; 32] { return Ok(()); }

        if computed_hash != expected {
            return Err(RegistryError::FahMismatch);
        }
        Ok(())
    }

    pub fn delete(&self, hook_id: u64) -> Result<(), RegistryError> {
        let key = HookManifestEntry::key_bytes(hook_id);
        self.db.delete(&key).map_err(Into::into)
    }
}

// ── Stub hash (FIX: STUB_NOT_FOR_PRODUCTION) ──────────────────────────
fn stub_hash_bytes(data: &[u8]) -> u32 {
    // STUB_NOT_FOR_PRODUCTION — djb2
    let mut h: u32 = 5381;
    for &b in data { h = h.wrapping_mul(33).wrapping_add(b as u32); }
    h
}
