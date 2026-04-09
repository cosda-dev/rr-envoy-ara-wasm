# ================================
# RR TOOLCHAIN MAKEFILE
# ================================

CARGO=cargo
TOOLCHAIN_MANIFEST=engine/hace/dev/toolchain/Cargo.toml
ENGINE_PATH=engine/rr/infra
ENGINE_CORE_PATH=engine/rr/infra/core
DNA_PATH=engine/rr/infra/dna
DNA_PID=rr-infra-dna.pid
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

.PHONY: ci
ci:
	@echo ">> CI pipeline"
	$(MAKE) nostd
	$(RR_VALIDATE) --path $(ENGINE_CORE_PATH) --strict --json

.PHONY: clean
clean:
	$(CARGO) clean
