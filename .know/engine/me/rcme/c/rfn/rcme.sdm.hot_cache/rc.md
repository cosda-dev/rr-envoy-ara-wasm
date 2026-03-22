# rc.md — Legal Intent: rcme.sdm.hot_cache
# Ý chí pháp lý — dùng cho dispute resolution RC-L3

---

## 1. Tên & Danh tính

**RFN:** `rcme.sdm.hot_cache` v1.0.0  
**Vai trò:** Bộ nhớ thực thi siêu tốc — SDM (State/DIM Memory) Hot Cache  
**Ưu tiên:** P0 — không có hot cache, RCVM dispatch không đạt latency target

---

## 2. Ý chí pháp lý (Fundamental Intention)

`rcme.sdm.hot_cache` không phải một cache thông thường. Nó là **bộ nhớ quyền lực có kiểm soát**:
- Chỉ lưu trữ các RC frame đã được **hiến định xác nhận** (từ `rcme.l1.constitution`)
- Mọi entry đều **sealed** — không ai đọc được plaintext bytecode từ cache
- TTL hoàn toàn **deterministic theo execution_epoch** — không phụ thuộc wall clock

Mục tiêu kỹ thuật: **<100ns read latency** cho hot path RCVM dispatch — đây là điều kiện để đạt "tốc độ ánh sáng" trong Rosa/Royda runtime.

---

## 3. Các thao tác và quyền hạn

| Operation | Ý nghĩa | Cần ALR? |
|---|---|---|
| `WARM` | Pre-load RC frames trước execution | ✅ |
| `READ` | Đọc từ cache — HIT hoặc MISS | ❌ |
| `WRITE` | Ghi execution result | ❌ |
| `INVALIDATE` | Hủy entry sau RC abort | ❌ |
| `SNAPSHOT` | DIM checkpoint lên Poly Ledger | ✅ |
| `FLUSH` | Xóa toàn bộ — session end / emergency | ✅ |

---

## 4. Nguyên tắc bất biến của Cache

**Nguyên tắc 1 — Constitution Gate:**  
Chỉ RC có `rc_id` nằm trong `constitution.verified_rc_ids` mới được cache. RC chưa verified = bị skip hoàn toàn, không phải abort.

**Nguyên tắc 2 — Sealed Payload Only:**  
Không bao giờ cache plaintext bytecode. Mọi `cache_value.sealed_payload` phải qua seal verification trước khi write.

**Nguyên tắc 3 — Deterministic LRU:**  
Eviction theo epoch_access tăng dần, tiebreaker là rc_id lexicographic. Cùng trạng thái cache + cùng input → cùng eviction. Replayable.

**Nguyên tắc 4 — Epoch-based TTL:**  
Dùng `execution_epoch` (monotonic counter) không phải wall clock. Đảm bảo TTL deterministic trên mọi node.

---

## 5. Quan hệ với DIM (Data ID Matrix)

SDM Hot Cache là **tầng nhanh nhất** của DIM trong RCME:

```
DIM-CORE       (Poly Ledger — immutable, chậm)
DIM-OVERLAY    (Local TEE storage — trung bình)
DIM-SNAPSHOT   (Checkpoint — theo epoch)
SDM Hot Cache  (In-memory sealed — <100ns ← đây)
```

SNAPSHOT operation đồng bộ trạng thái hot cache xuống DIM-SNAPSHOT → ghi lên Poly Ledger.

---

## 6. Giới hạn tài nguyên

- **Max entries:** 4,096 entries  
- **Max entry size:** 64KB  
- **Max total:** 256MB  
- **Latency target:** <100ns read (hot path)

---

## 7. Thông tin CSA

- **Phê duyệt bởi:** CSA  
- **Ngày:** 2026-03-10  
- **Ref canon:** `ha:/.hace/rc/240/RCME-V2-SPEC.md` § III.4 (branch_state_isolation)  
- **Ref DIM:** `ha:/.hace/rc/240/RC-FRAMEWORK-v2.4.0-GREENPAPER.ail` §XII (Poly Ledger)
