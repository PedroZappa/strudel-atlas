# Makefile — strudel-atlas
#
# Convenience wrapper around Cargo and project verification commands.
# Cargo.toml and Cargo.lock define the Rust package; this Makefile provides a
# stable command surface for common development workflows.
#
# Read-only inspection of this file needs no approval; changing it does.

#==============================================================================#
#                                  CONFIG                                      #
#==============================================================================#

ifeq ($(OS),Windows_NT)
$(error Windows is not supported)
endif

# Project metadata
PROJECT := strudel-atlas
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
DESCRIPTION := Structured, version-aware reference knowledge for the Strudel ecosystem

# Tools
CARGO ?= cargo
RUSTFMT ?= rustfmt

# Directories
SRC_DIR := src
DOCS_DIR := docs
TARGET_DIR := target

# Test inputs (override on the command line)
TEST_FILTER ?=
CARGO_TEST_FLAGS ?=
CARGO_BUILD_FLAGS ?=
CARGO_CLIPPY_FLAGS ?= --all-targets --all-features -- -D warnings

# Colors. tput is silenced when TERM is unset (for example in CI), leaving the
# escape sequences empty without polluting every make invocation with errors.
B = $(shell tput bold 2>/dev/null)
RED = $(shell tput setaf 1 2>/dev/null)
GRN = $(shell tput setaf 2 2>/dev/null)
YEL = $(shell tput setaf 3 2>/dev/null)
BLU = $(shell tput setaf 4 2>/dev/null)
MAG = $(shell tput setaf 5 2>/dev/null)
CYA = $(shell tput setaf 6 2>/dev/null)
D = $(shell tput sgr0 2>/dev/null)

# Message vars
_SUCCESS = [$(GRN)SUCCESS$(D)]
_INFO    = [$(BLU)INFO$(D)]

.PHONY: all build check test bench bench-check fmt fmt-check lint doc doc-check generate clean verify ci docs help

#==============================================================================#
#                                  RULES                                       #
#==============================================================================#

##@ Compilation Rules 🏗

all: build	## Build the library (default)

build:	## Compile the Rust library
	@echo "$(YEL)Building $(PROJECT)...$(D)"
	@$(CARGO) build $(CARGO_BUILD_FLAGS)
	@echo "$(YEL)* $(_SUCCESS) Build completed$(D)"

check:	## Type-check the Rust library without producing build artifacts
	@echo "$(YEL)Checking $(PROJECT)...$(D)"
	@$(CARGO) check $(CARGO_BUILD_FLAGS)
	@echo "$(YEL)* $(_SUCCESS) Check completed$(D)"

##@ Testing Rules ✅

test:	## Run Rust tests (TEST_FILTER=<pattern> restricts test names)
	@echo "$(YEL)Running tests...$(D)"
	@$(CARGO) test $(CARGO_TEST_FLAGS) $(if $(TEST_FILTER),$(TEST_FILTER),)
	@echo "$(YEL)* $(_SUCCESS) Tests completed$(D)"

##@ Quality Rules 🔍

fmt:	## Format Rust source files
	@echo "$(YEL)Formatting source files...$(D)"
	@$(CARGO) fmt --all
	@echo "$(YEL)* $(_SUCCESS) Source files formatted$(D)"

fmt-check:	## Verify Rust formatting
	@echo "$(YEL)Checking source formatting...$(D)"
	@$(CARGO) fmt --all -- --check
	@echo "$(YEL)* $(_SUCCESS) Source formatting is clean$(D)"

lint:	## Run Clippy lints and treat warnings as errors
	@echo "$(YEL)Running Clippy...$(D)"
	@$(CARGO) clippy $(CARGO_CLIPPY_FLAGS)
	@echo "$(YEL)* $(_SUCCESS) Clippy checks completed$(D)"

##@ Performance 📊

bench:	## Measure p50/p95/p99 and peak RSS and write benchmarks/baseline.json
	@$(CARGO) run --release --quiet --example benchmark

bench-check:	## Compare a fresh measurement against benchmarks/baseline.json (advisory)
	@$(CARGO) run --release --quiet --example benchmark -- --check benchmarks/baseline.json

##@ Verification ✅

doc-check:	## Build API docs with warnings and broken links treated as errors
	@echo "$(YEL)Checking documentation...$(D)"
	@RUSTDOCFLAGS="-D warnings -D rustdoc::broken_intra_doc_links" $(CARGO) doc --no-deps $(CARGO_BUILD_FLAGS) --all-features
	@echo "$(YEL)* $(_SUCCESS) Documentation checks completed$(D)"

verify: fmt-check lint check test doc-check	## Run formatting, lint, type-check, test, and doc gates

ci: verify	## Run the CI gate locally

##@ Documentation 📚

doc:	## Build Rust API documentation
	@echo "$(YEL)Building documentation...$(D)"
	@$(CARGO) doc --no-deps $(CARGO_BUILD_FLAGS)
	@echo "$(YEL)* $(_SUCCESS) Documentation built$(D)"

docs:	## List project documentation in docs/
	@echo "$(YEL)Documentation in $(DOCS_DIR):$(D)"
	@find "$(DOCS_DIR)" -name '*.md' | sort

generate: build	## Regenerate committed export artifacts from canonical data
	@echo "$(YEL)Generating exports...$(D)"
	@mkdir -p generated
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format json > generated/dataset.json
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format compact-json > generated/dataset.compact.json
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format markdown > generated/reference.md
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format meta > generated/dataset.meta.json
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format sources > generated/sources.json
	@$(CARGO) run --quiet -- --root "$(CURDIR)" export --format live-docs-normalized > generated/live-docs-normalized.json
	@echo "$(YEL)* $(_SUCCESS) Exports regenerated$(D)"

##@ Utility Rules 🛠

clean:	## Remove Cargo build artifacts
	@echo "$(YEL)Removing build artifacts...$(D)"
	@$(CARGO) clean
	@echo "$(YEL)* $(_SUCCESS) Build artifacts cleaned$(D)"

##@ Help 󰛵

help:	## Display this help page
	@awk 'BEGIN {FS = ":.*##"; \
			printf "\n=> Usage:\n\tmake $(GRN)<target>$(D)\n"} \
		/^[a-zA-Z_0-9-]+:.*?##/ { \
			printf "\t$(GRN)%-18s$(D) %s\n", $$1, $$2 } \
		/^##@/ { \
			printf "\n=> %s\n", substr($$0, 5) } ' Makefile
