---
id: "START_HERE"
intent: QUICK_REFERENCE
type: navigation_guide
status: ACTIVE
locale: vi-85
---

# 🚀 HACE CLI v1.0 — START HERE

> Bạn đang ở đâu trong hành trình? Chọn bất kỳ một để bắt đầu.

---

## 👔 Tôi là CEO (Gà Tổng / Level 4)

### Tôi muốn...

**... biết overview CLI là gì:**
→ Đọc [EXECUTIVE-SUMMARY.md](EXECUTIVE-SUMMARY.md) (10 min)

**... hiểu quyền của tôi:**
→ Xem [governance-rules.md → HI-Enforce section](g/governance-rules.md#2-hi-enforce-commands)

**... ghi đè một quyết định:**
→ Tìm lệnh [`enforce:--over-right`](d/hi-enforce-qa-commands.md#enforce-commands)

**... commit thực tại vào Ledger:**
→ Tìm lệnh [`seal`](d/hi-enforce-qa-commands.md#2-seal-commands)

---

## 🏗️ Tôi là Architect (CSA / CRD / CTO / Level 3)

### Tôi muốn...

**... master toàn bộ CLI:**
→ Đọc theo thứ tự:
1. [c/cli-core-v1.0.clo](c/cli-core-v1.0.clo) - Foundation (30 min)
2. [d/ar-sync-commands.md](d/ar-sync-commands.md) - Build (45 min)
3. [d/lg-sync-commands.md](d/lg-sync-commands.md) - Verify (30 min)
4. [g/governance-rules.md](g/governance-rules.md) - Rules (30 min)
5. [a/actor-specs.md](a/actor-specs.md) - Agents (30 min)

**... thiết kế một Engine mới:**
→ [ar-sync-commands.md → FEM section](d/ar-sync-commands.md#1-fem-commands-foundation-engine-management)

**... xây dựng component (NEP):**
→ [ar-sync-commands.md → NEP section](d/ar-sync-commands.md#2-nep-commands-engine-part)

**... kết tinh & khóa sản phẩm:**
→ [ar-sync-commands.md → CEP section](d/ar-sync-commands.md#3-cep-commands-crystallization)

**... kiểm tra compliance pháp lý:**
→ [lg-sync-commands.md → LG & K-Mother sections](d/lg-sync-commands.md)

**... triển khai chính sách:**
→ [lg-sync-commands.md → Policy Commands](d/lg-sync-commands.md#3-policy-commands)

---

## 🔨 Tôi là Artisan (T3C / Producer / Level 2)

### Tôi muốn...

**... bắt đầu nhanh:**
→ Đọc [EXECUTIVE-SUMMARY.md → Ten Core Workflows](EXECUTIVE-SUMMARY.md#-ten-core-workflows)

**... tạo component mới:**
→ [ar-sync-commands.md → nep:create](d/ar-sync-commands.md#hace-nepcreate-part_name--engine-target-type-type)

**... làm việc với component:**
→ [ar-sync-commands.md → NEP & CEP sections](d/ar-sync-commands.md#2-nep-commands-engine-part)

**... kiểm tra & test code:**
→ [hi-enforce-qa-commands.md → QA Commands](d/hi-enforce-qa-commands.md#2-qa-commands-quality-assurance)

**... deployment component:**
→ [ar-sync-commands.md → cep:publish](d/ar-sync-commands.md#hace-ceppublish--realm-realm--release-notes-file)

---

## 👷 Tôi là Operator (Level 1)

### Tôi muốn...

**... thu thập yêu cầu (RIP):**
→ [in-sync-commands.md → RIP Commands](d/in-sync-commands.md#1-rip-commands-requirements-input-process)

**... tạo RDP package:**
→ [in-sync-commands.md → RDP Commands](d/in-sync-commands.md#2-rdp-commands-requirement-delivery-process)

**... forge intent từ RDP:**
→ [in-sync-commands.md → LIP Commands](d/in-sync-commands.md#3-lip-commands-logic-intent-process)

**... check syntax nhanh:**
→ [hi-enforce-qa-commands.md → check command](d/hi-enforce-qa-commands.md#hace-check---all---fix)

**... chạy test:**
→ [hi-enforce-qa-commands.md → test command](d/hi-enforce-qa-commands.md#hace-test---engine-id---verbose---coverage)

**... xem danh sách engine:**
→ [hi-enforce-qa-commands.md → list command](d/hi-enforce-qa-commands.md#3-meta-commands)

---

## 🧪 Tôi là Early Adopter (Thử Experimental Features)

### Tôi muốn...

**... thử A2A protocol (Agent-to-Agent):**
→ [x/experimental-features.md → A2A Protocol](x/experimental-features.md#1-a2a-protocol-tunneling-ant-tubes)

**... khám phá Fractal hierarchies:**
→ [x/experimental-features.md → Fractal](x/experimental-features.md#2-fractal-engine-hierarchies)

**... dùng interactive mode:**
→ [x/experimental-features.md → Interactive Prompt](x/experimental-features.md#4-interactive-prompt-mode)

**... cài đặt plugin:**
→ [x/experimental-features.md → Plugin System](x/experimental-features.md#7-cli-plugin-system)

---

## ⚙️ Tôi là DevOps / SRE (Deploy & Operate)

### Tôi muốn...

**... hiểu cách CLI chạy:**
→ [r/runtime-spec.md](r/runtime-spec.md) (đầy đủ)

**... cài đặt CLI:**
→ [r/runtime-spec.md → Binary & Execution](r/runtime-spec.md#1-binary--execution)

**... setup environment:**
→ [r/runtime-spec.md → Environment Variables](r/runtime-spec.md#2-environment-variables)

**... debug issues:**
→ [r/runtime-spec.md → Error Handling](r/runtime-spec.md#6-error-handling)

**... monitor performance:**
→ [r/runtime-spec.md → Performance & Limits](r/runtime-spec.md#7-performance--limits)

---

## 📊 Summary Table

| Tôi là... | Bắt đầu dưới | Thời gian | Docs chính |
|-----------|------------|----------|-----------|
| **CEO** | EXECUTIVE-SUMMARY | 10 min | g/governance-rules |
| **Architect** | c/cli-core-v1.0 | 3 hours | d/* + g/* + a/* |
| **Artisan** | EXECUTIVE-SUMMARY | 1 hour | d/ar-sync + d/hi-enforce |
| **Operator** | d/in-sync | 1 hour | d/in-sync + d/hi-enforce |
| **DevOps/SRE** | r/runtime-spec | 2 hours | r/runtime-spec |
| **Researcher** | index.mto | varies | d/x/r/g/a/* |

---

## 🎯 10 Most Important Commands

```bash
# CREATE & BUILD
hace fem:new payment-gateway              # Tạo engine mới
hace nep:create plg-stripe --engine ...   # Xây component
hace cep:seal payment-gateway             # Khóa sản phẩm

# VERIFY & APPROVE
hace lg:verify <artifact>                 # Kiểm pháp lý
hace k-mother:judge <artifact>            # Phán quyết

# DEPLOY & MANAGE
hace cep:publish --realm ho://            # Deploy
hace policy:push policy.yaml              # Đẩy chính sách

# QA & TEST
hace test --engine <id>                   # Chạy test
hace check --all                          # Kiểm tra syntax

# POWER COMMANDS (CEO ONLY)
hace enforce --over-right --force         # Ghi đè cưỡng bức
hace seal <engine>                        # Commit Ledger
```

---

## 🔥 Emergency Commands

**If security breach:** `hace enforce --over-right <engine> --force --reason "Security breach"`

**If engine corrupted:** `hace rollback <engine> --to-version <ver>`

**If need full audit:** `hace audit <engine> --deep --csa-approval`

---

## 📚 Full File Listing

```
ha:/.know/topics/hace-cli/
├── START_HERE.md                  👈 You are here
├── EXECUTIVE-SUMMARY.md           📋 Business overview
├── readme.ail                     📖 Topic intro
├── index.mto                      🗂️  Docs index
├── changelogs.ail                 📝 Version history
├── meta.ail                       ⚙️  Metadata
│
├── c/                             🔒 CANON (Sealed)
│   └── cli-core-v1.0.clo          ⭐ Core spec (foundation)
│
├── d/                             ✏️  DEVELOPMENT (Active)
│   ├── in-sync-commands.md        🔹 RIP/RDP/LIP
│   ├── ar-sync-commands.md        🔹 FEM/NEP/CEP
│   ├── lg-sync-commands.md        🔹 Legal/Policy
│   └── hi-enforce-qa-commands.md  🔹 Control/QA
│
├── x/                             🧪 EXPERIMENTAL (Prototypes)
│   └── experimental-features.md   ✨ Early features
│
├── r/                             ⚙️  RUNTIME (Deployment)
│   └── runtime-spec.md            📖 Execution spec
│
├── g/                             ⚖️  GOVERNANCE (Rules)
│   └── governance-rules.md        📋 Authority/Compliance
│
└── a/                             🤖 ACTORS (Agents)
    └── actor-specs.md             🔗 A2A protocol
```

---

## 🎓 Learning Paths (Time Estimates)

### Path 1: Quick Start (1-2 hours)
```
1. EXECUTIVE-SUMMARY.md (10 min)
2. in-sync-commands.md (30 min)
3. Try: hace rip:harvest, has rdp:ingest, hace lip:forge (20 min)
4. hi-enforce-qa-commands.md / check & test sections (20 min)
5. Try: hace check --all, hace test (10 min)
```
**Result:** Can operate L1 commands

---

### Path 2: Builder (3-4 hours)
```
Prerequisite: Complete Path 1
1. ar-sync-commands.md / FEM section (40 min)
2. Try: hace fem:new, hace fem:list (10 min)
3. ar-sync-commands.md / NEP & CEP (40 min)
4. Try: hace nep:create, hace cep:seal (20 min)
5. ar-sync-commands.md / Blueprint (20 min)
6. Try: hace blueprint:audit (10 min)
```
**Result:** Can build & architect engines

---

### Path 3: Expert (6-8 hours)
```
Prerequisite: Complete Paths 1-2
1. c/cli-core-v1.0.clo / full (1 hour)
2. lg-sync-commands.md / full (1 hour)
3. governance-rules.md / full (1 hour)
4. actor-specs.md / full (1 hour)
5. Practice multi-sig, policy, A2A (2-3 hours)
```
**Result:** Can govern & coordinate all systems

---

## 🆘 Need Help?

| Question | Where to Find | Time |
|----------|---------------|------|
| "How do I...?" | EXECUTIVE-SUMMARY | 5 min |
| "What does `hacer X` do?" | Search in d/ | 2 min |
| "Can I do ...?" | governance-rules.md | 5 min |
| "Why is it not working?" | r/runtime-spec.md | 10 min |
| "What's the whole architecture?" | c/cli-core-v1.0.clo | 30 min |
| "How do agents talk?" | a/actor-specs.md | 20 min |

---

## ✅ Checklist: First Time Setup

- [ ] Read EXECUTIVE-SUMMARY.md
- [ ] Choose your learning path based on role
- [ ] Read the first recommended document
- [ ] Run first command in dev environment
- [ ] Join #hace-cli Slack for community
- [ ] Bookmark this START_HERE file
- [ ] Check governance rules for your level
- [ ] Practice with a test engine

---

## 🎉 You're Ready!

**Next Step:** Pick your role above and start reading.

**Questions?** Post in `#hace-cli` Slack.

**Found a bug?** Create an issue with your version: `hacer --version`

---

**Last Updated:** 2026-03-19  
**Version:** 1.0.0  
**Status:** ✅ Production Ready

Happy Hacking! 🚀
