# The checks every change passes, declared once for land (`land --route local` runs `make land-check` on the merged
# tree in a fresh worktree before main moves; decision 2026-12-09-land-merges-locally-github-a-mirror) and run by CI's
# tad workflow the same: the data valid and canonical, the pages fresh (`make verify`). tad is the pinned one -
# bin/install-tad.sh, its checksum checked - kept under the cache, one folder per pin, never in ~/.local/bin. The
# Arch package builds are release steps (.github/workflows/arch-*.yml), not checks.
TOOLS := $(or $(XDG_CACHE_HOME),$(HOME)/.cache)/rust-ide-one/tools/$(shell cat knowledge-base/bin/install-tad.sh | sha256sum | cut -c1-16)
export PATH := $(TOOLS):$(PATH)

.PHONY: land-check
land-check: $(TOOLS)/tad
	tad engine >/dev/null
	$(MAKE) verify

$(TOOLS)/tad:
	TAD_DEST=$(TOOLS) ./knowledge-base/bin/install-tad.sh

# Thin entry point. The data engine is tad (creation-guidelines/tad-engine), a released Rust tool;
# tables.toml declares the tables and the rules across them.
SHELL := /bin/bash
TAD ?= tad
# The format of the rendered pages: md (the default), rst, or both as md,rst.
export DOCS_FORMAT ?= md

.PHONY: setup check canon render sql verify land-check
setup:            ## install tad from its pinned release (its checksum checked)
	./knowledge-base/bin/install-tad.sh
	$(TAD) engine
check:            ## every row and every rule across tables (tables.toml)
	$(TAD) check
canon:            ## rewrite data/ in canonical form (only when it checks out)
	$(TAD) canon
render:           ## data/ -> docs/, and DESIGN.md, FEATURES.md, THREADS.md, KERNEL.md from their named queries
	$(TAD) render
	set -o pipefail; $(TAD) q design --format json | jq -r '.[].md' > DESIGN.md.new && mv DESIGN.md.new DESIGN.md
	set -o pipefail; $(TAD) q features-doc --format json | jq -r '.[].md' > FEATURES.md.new && mv FEATURES.md.new FEATURES.md
	set -o pipefail; $(TAD) q threads-doc --format json | jq -r '.[].md' > THREADS.md.new && mv THREADS.md.new THREADS.md
	set -o pipefail; $(TAD) q kernel-doc --format json | jq -r '.[].md' > KERNEL.md.new && mv KERNEL.md.new KERNEL.md
	set -o pipefail; $(TAD) q arch-doc --format json | jq -r '.[].md' > ARCH.md.new && mv ARCH.md.new ARCH.md
sql:              ## ask the data in SQL: make sql Q="SELECT ..." (a change is kept only if every rule holds)
	$(TAD) sql "$(Q)"
verify: check     ## what CI runs: data is valid and canonical, docs are fresh
	@before="$$(find knowledge-base/data knowledge-base/docs DESIGN.md FEATURES.md THREADS.md ARCH.md -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	$(TAD) canon && $(MAKE) -s render || exit 1; \
	after="$$(find knowledge-base/data knowledge-base/docs DESIGN.md FEATURES.md THREADS.md ARCH.md -type f -print0 | sort -z | xargs -0 sha256sum)"; \
	if [ "$$before" != "$$after" ]; then \
	  echo "data/, docs/ or DESIGN.md was not canonical/fresh and has been rewritten. Review and commit:"; \
	  diff <(echo "$$before") <(echo "$$after") || true; exit 1; \
	fi; echo "verify: data canonical, docs and DESIGN.md fresh"
