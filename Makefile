# ================================
# RR TOOLCHAIN MAKEFILE
# ================================

CARGO=cargo
TOOLCHAIN_MANIFEST=engine/hace/dev/toolchain/Cargo.toml
ENGINE_PATH=engine/rr/infra
ENGINE_CORE_PATH=engine/rr/infra/core
DNA_PATH=engine/rr/infra/dna
DNA_PID=rr-infra-dna.pid
ACM_PATH=engine/rr/infra/acm
ACM_PID=rr-infra-acm.pid
HOOKS_PATH=engine/rr/infra/hooks
IME_PATH=engine/rr/infra/ime
IO_PATH=engine/rr/infra/io
HOOKS_PID=rr-infra-hooks.pid
IME_PID=rr-infra-ime.pid
IO_PID=rr-infra-io.pid
CORE_PID=rr-infra-core.pid

RR_VALIDATE=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-validate --
RR_FIX=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-fix --
RR_HYGIENE=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-hygiene-fix --
RR_HYGIENE_AUDIT=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-hygiene-audit --
RR_ATTR_VALIDATE=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-attr-validate --
RR_SEAL=$(CARGO) run -q --manifest-path $(TOOLCHAIN_MANIFEST) -p cargo-rr-seal --

.PHONY: dev
dev:
	@echo ">> Dev pipeline"
	$(RR_FIX) --path $(ENGINE_CORE_PATH) --apply || true
	$(RR_VALIDATE) --path $(ENGINE_CORE_PATH)

.PHONY: build
build:
	@echo ">> Build root workspace"
	$(CARGO) build

.PHONY: release
release:
	@echo ">> Release build root workspace"
	$(CARGO) build --release

.PHONY: nostd
nostd:
	@echo ">> Checking no_std"
	$(CARGO) check --manifest-path engine/rr/infra/core/Cargo.toml --no-default-features

.PHONY: validate
validate:
	@echo ">> Integrated RR Validate"
	$(RR_VALIDATE) --path $(ENGINE_CORE_PATH) --strict

.PHONY: fix
fix:
	@echo ">> Auto Fix"
	$(RR_FIX) --path $(ENGINE_CORE_PATH) --apply

.PHONY: hygiene
hygiene:
	@echo ">> Hygiene Fix"
	$(RR_HYGIENE) --path $(ENGINE_CORE_PATH) --apply

.PHONY: hygiene-audit
hygiene-audit:
	@echo ">> Hygiene Audit"
	$(RR_HYGIENE_AUDIT) --path $(ENGINE_CORE_PATH)

.PHONY: attr-validate
attr-validate:
	@echo ">> Attribute Validate"
	$(RR_ATTR_VALIDATE) --path $(ENGINE_CORE_PATH)

.PHONY: seal-check
seal-check:
	@echo ">> SEAL CHECK"
	$(MAKE) hygiene-audit
	$(MAKE) attr-validate
	$(MAKE) nostd
	$(RR_VALIDATE) --path $(ENGINE_CORE_PATH) --strict

.PHONY: all
all:
	@echo ">> FULL PIPELINE"
	$(MAKE) hygiene
	$(MAKE) fix
	$(MAKE) nostd
	$(MAKE) validate
	$(MAKE) build

.PHONY: seal
seal:
	@echo ">> SEAL rr-infra-core"
	$(MAKE) seal-check
	$(CARGO) check --manifest-path engine/rr/infra/core/Cargo.toml --no-default-features
	$(RR_SEAL) --path $(ENGINE_CORE_PATH) --id rr-infra-core --out rr-infra-core.pid
	@echo ">> SEALED SUCCESSFULLY"

.PHONY: seal-dna
seal-dna:
	@echo ">> SEAL rr-infra-dna"
	$(RR_HYGIENE_AUDIT) --path $(DNA_PATH)
	$(RR_ATTR_VALIDATE) --path $(DNA_PATH)
	$(RR_VALIDATE) --path $(DNA_PATH) --strict
	$(CARGO) check --manifest-path $(DNA_PATH)/Cargo.toml --no-default-features
	@test -f $(CORE_PID) || (echo "Missing $(CORE_PID). Seal core first."; exit 1)
	$(RR_SEAL) --path $(DNA_PATH) --id rr-infra-dna --out $(DNA_PID)
	@CORE_HASH=$$(awk '/^hash:/{print $$2}' $(CORE_PID)); \
	  printf "\ndependency:\n  core_hash: \"%s\"\n" "$$CORE_HASH" >> $(DNA_PID)
	@grep -q "status: SEALED" $(DNA_PID) || (echo "DNA seal verification failed"; exit 1)
	@echo ">> DNA SEALED: $(DNA_PID)"

.PHONY: seal-acm
seal-acm:
	@echo ">> SEAL rr-infra-acm"
	$(RR_HYGIENE_AUDIT) --path $(ACM_PATH)
	$(RR_ATTR_VALIDATE) --path $(ACM_PATH)
	$(RR_VALIDATE) --path $(ACM_PATH) --strict
	$(CARGO) check --manifest-path $(ACM_PATH)/Cargo.toml --no-default-features
	@test -f $(CORE_PID) || (echo "Missing $(CORE_PID). Seal core first."; exit 1)
	@test -f $(DNA_PID) || (echo "Missing $(DNA_PID). Seal dna first."; exit 1)
	$(RR_SEAL) --path $(ACM_PATH) --id rr-infra-acm --out $(ACM_PID)
	@CORE_HASH=$$(awk '/^hash:/{print $$2}' $(CORE_PID)); \
	  DNA_HASH=$$(awk '/^hash:/{print $$2}' $(DNA_PID)); \
	  printf "\ndependency:\n  core_hash: \"%s\"\n  dna_hash: \"%s\"\n" "$$CORE_HASH" "$$DNA_HASH" >> $(ACM_PID)
	@grep -q "status: SEALED" $(ACM_PID) || (echo "ACM seal verification failed"; exit 1)
	@echo ">> ACM SEALED: $(ACM_PID)"

.PHONY: pre-seal-hooks
pre-seal-hooks:
	@echo ">> PRE-SEAL rr-infra-hooks"
	$(RR_HYGIENE_AUDIT) --path $(HOOKS_PATH)
	$(RR_ATTR_VALIDATE) --path $(HOOKS_PATH)
	$(RR_VALIDATE) --path $(HOOKS_PATH) --strict
	$(CARGO) check --manifest-path $(HOOKS_PATH)/Cargo.toml --no-default-features
	$(CARGO) check --manifest-path $(HOOKS_PATH)/Cargo.toml --no-default-features --features registry_sdm
	@echo ">> hooks pre-seal gates PASSED"

.PHONY: pre-seal-ime
pre-seal-ime:
	@echo ">> PRE-SEAL rr-infra-ime"
	$(RR_HYGIENE_AUDIT) --path $(IME_PATH)
	$(RR_ATTR_VALIDATE) --path $(IME_PATH)
	$(RR_VALIDATE) --path $(IME_PATH) --strict
	$(CARGO) check --manifest-path $(IME_PATH)/Cargo.toml --no-default-features
	@echo ">> ime pre-seal gates PASSED"

.PHONY: pre-seal-io
pre-seal-io:
	@echo ">> PRE-SEAL rr-infra-io"
	$(RR_HYGIENE_AUDIT) --path $(IO_PATH)
	$(RR_ATTR_VALIDATE) --path $(IO_PATH)
	$(RR_VALIDATE) --path $(IO_PATH) --strict
	$(CARGO) check --manifest-path $(IO_PATH)/Cargo.toml --no-default-features
	@echo ">> io pre-seal gates PASSED"

.PHONY: seal-io
seal-io:
	@echo ">> SEAL rr-infra-io"
	$(MAKE) pre-seal-io
	@test -f $(CORE_PID) || (echo "Missing $(CORE_PID). Seal core first."; exit 1)
	@test -f $(DNA_PID) || (echo "Missing $(DNA_PID). Seal dna first."; exit 1)
	@test -f $(IME_PID) || (echo "Missing $(IME_PID). Seal ime first."; exit 1)
	@test -f $(HOOKS_PID) || (echo "Missing $(HOOKS_PID). Seal hooks first."; exit 1)
	$(RR_SEAL) --path $(IO_PATH) --id rr-infra-io --out $(IO_PID)
	@CORE_HASH=$$(awk '/^hash:/{print $$2}' $(CORE_PID)); \
	  DNA_HASH=$$(awk '/^hash:/{print $$2}' $(DNA_PID)); \
	  IME_HASH=$$(awk '/^hash:/{print $$2}' $(IME_PID)); \
	  HOOKS_HASH=$$(awk '/^hash:/{print $$2}' $(HOOKS_PID)); \
	  printf "\ndependency:\n  core_hash: \"%s\"\n  dna_hash: \"%s\"\n  ime_hash: \"%s\"\n  hooks_hash: \"%s\"\n" "$$CORE_HASH" "$$DNA_HASH" "$$IME_HASH" "$$HOOKS_HASH" >> $(IO_PID)
	@grep -q "status: SEALED" $(IO_PID) || (echo "IO seal verification failed"; exit 1)
	@echo ">> IO SEALED: $(IO_PID)"

.PHONY: seal-ime
seal-ime:
	@echo ">> SEAL rr-infra-ime"
	$(MAKE) pre-seal-ime
	@test -f $(CORE_PID) || (echo "Missing $(CORE_PID). Seal core first."; exit 1)
	@test -f $(DNA_PID) || (echo "Missing $(DNA_PID). Seal dna first."; exit 1)
	$(RR_SEAL) --path $(IME_PATH) --id rr-infra-ime --out $(IME_PID)
	@CORE_HASH=$$(awk '/^hash:/{print $$2}' $(CORE_PID)); \
	  DNA_HASH=$$(awk '/^hash:/{print $$2}' $(DNA_PID)); \
	  printf "\ndependency:\n  core_hash: \"%s\"\n  dna_hash: \"%s\"\n" "$$CORE_HASH" "$$DNA_HASH" >> $(IME_PID)
	@grep -q "status: SEALED" $(IME_PID) || (echo "IME seal verification failed"; exit 1)
	@echo ">> IME SEALED: $(IME_PID)"

.PHONY: seal-hooks
seal-hooks:
	@echo ">> SEAL rr-infra-hooks"
	$(MAKE) pre-seal-hooks
	@test -f $(CORE_PID) || (echo "Missing $(CORE_PID). Seal core first."; exit 1)
	@test -f $(IME_PID) || (echo "Missing $(IME_PID). Seal ime first."; exit 1)
	$(RR_SEAL) --path $(HOOKS_PATH) --id rr-infra-hooks --out $(HOOKS_PID)
	@CORE_HASH=$$(awk '/^hash:/{print $$2}' $(CORE_PID)); \
	  IME_HASH=$$(awk '/^hash:/{print $$2}' $(IME_PID)); \
	  printf "\ndependency:\n  core_hash: \"%s\"\n  ime_hash: \"%s\"\n" "$$CORE_HASH" "$$IME_HASH" >> $(HOOKS_PID)
	@grep -q "status: SEALED" $(HOOKS_PID) || (echo "Hooks seal verification failed"; exit 1)
	@echo ">> HOOKS SEALED: $(HOOKS_PID)"

.PHONY: ci
ci:
	@echo ">> CI pipeline"
	$(MAKE) nostd
	$(RR_VALIDATE) --path $(ENGINE_CORE_PATH) --strict --json

.PHONY: clean
clean:
	$(CARGO) clean
