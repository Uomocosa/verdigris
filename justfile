[unix]
set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

[windows]
set shell := ["powershell.exe", "-NoLogo", "-Command"]

# Build outside `[R] Rust` (the path has spaces); persistent, portable.
export CARGO_TARGET_DIR := env("CARGO_TARGET_DIR", env("HOME") / ".cache/cargo-target" / file_name(justfile_directory()))

# Toolchain: rust-toolchain.toml (nightly).
# Extra tools: cargo-nextest, just, lele-lint / lele-bevy-lint, prek.

# At most three clippy runs at a time on this PC: more of them run out of memory and wait for the disk.
_check_slot := if os() == "linux" { "flock /tmp/verdigris-check-$(( $$ % 3 )).lock" } else { "" }

# Headless GPUI previews use the software Vulkan driver for deterministic teardown.
_lavapipe := if os() == "linux" { `ls /usr/share/vulkan/icd.d/lvp_icd*.json 2>/dev/null | head -n1` } else { "" }

# One test build at a time on this PC, in order of arrival: several at once run out of memory and
# take as long as one after the other. Agents working in other copies share this lock. Only the
# build waits: the tests themselves need little memory and run beside another copy's build.
_queue := if os() == "linux" { "flock /tmp/verdigris-build.lock" } else { "" }

[doc('Show this recipe list.')]
default:
    @just --list --unsorted

[group('dev')]
[doc('Build the whole workspace (all targets, all features).')]
build:
    cargo build --workspace --all-targets --all-features

[group('dev')]
[doc('Build every plugin guest (private: tp, test and slow depend on it).')]
_wasm:
    cargo build --profile plugin --target wasm32-unknown-unknown -p magic-rules-wasm -p wasm-cards-guest -p wasm-mill-guest

[group('dev')]
[doc('All tests of ONE package, without stopping at the first failure: once, when a job is written.')]
tp PACKAGE: _wasm
    {{ _queue }} cargo nextest run -p {{ PACKAGE }} --tests --all-features --no-run
    TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run -p {{ PACKAGE }} --tests --all-features --no-tests=pass --no-fail-fast

[group('dev')]
[doc('Run the Criterion benches (by hand; not part of test or the hooks).')]
bench *FLAGS:
    cargo bench -p verdigris-rule-engine --features testing {{ FLAGS }}

[group('dev')]
[doc('Clippy plus verdigris-lint for one package (e.g. just check-crate verdigris-game).')]
check-crate CRATE:
    #!/usr/bin/env bash
    set -euo pipefail
    case "{{ CRATE }}" in
        vocabulary-macros) dir=crates/vocabulary-macros ;;
        verdigris-rule-engine) dir=crates/rule-engine ;;
        verdigris-plugin) dir=crates/plugin ;;
        verdigris-parser) dir=plugins/magic/parser ;;
        verdigris-game) dir=crates/game ;;
        verdigris-ui) dir=crates/ui ;;
        verdigris-server) dir=crates/server ;;
        verdigris-p2p) dir=crates/p2p ;;
        verdigris-lint) dir=crates/verdigris-lint ;;
        magic-vocabulary) dir=plugins/magic/vocabulary ;;
        magic-engine) dir=plugins/magic/engine ;;
        magic-rules) dir=plugins/magic/rules ;;
        magic-rules-wasm) dir=plugins/magic/rules-wasm ;;
        wasm-cards-guest) dir=plugins/examples/custom-cards ;;
        wasm-mill-guest) dir=crates/rule-engine/tests/fixtures/wasm_mill_guest ;;
        casebook) dir=crates/casebook ;;
        frogmyr) dir=crates/frogmyr ;;
        frogmyr-macros) dir=crates/frogmyr-macros ;;
        mirrorworks) dir=crates/mirrorworks ;;
        *)
            echo "check-crate: unknown crate '{{ CRATE }}'; known: vocabulary-macros verdigris-rule-engine verdigris-plugin verdigris-parser verdigris-game verdigris-ui verdigris-server verdigris-p2p verdigris-lint magic-vocabulary magic-engine magic-rules magic-rules-wasm wasm-cards-guest wasm-mill-guest casebook frogmyr frogmyr-macros mirrorworks" >&2
            exit 1
            ;;
    esac
    cargo clippy -p {{ CRATE }} --all-targets --all-features -- -D warnings
    cargo run --quiet -p verdigris-lint -- --config lele.toml "$dir"

[group('dev')]
[doc('Check formatting (cargo fmt -- --check).')]
fmt:
    #!/usr/bin/env bash
    # Both run, so one look shows everything
    bad=0
    cargo fmt -- --check || bad=1
    lele-fmt --check --config lele.toml || bad=1
    exit $bad

[group('dev')]
[doc('Lint the whole workspace; warnings deny the gate.')]
clippy:
    {{ _check_slot }} cargo clippy --workspace --all-targets --all-features -- -D warnings

[group('dev')]
[doc('Run verdigris-lint (all lele-lint and lele-bevy-lint rules) over every workspace crate dir.')]
lint:
    #!/usr/bin/env bash
    # Every crate runs, so one look shows everything
    cargo build --quiet -p verdigris-lint || exit 1
    bad=0
    lint() { "$CARGO_TARGET_DIR/debug/verdigris-lint" --config lele.toml "$@" || bad=1; }
    lint --check crates/rule-engine
    for crate in rule-engine plugin vocabulary-macros game ui server p2p verdigris-lint casebook frogmyr frogmyr-macros mirrorworks; do
        lint "crates/$crate"
    done
    lint "plugins/magic/vocabulary"
    lint "plugins/magic/engine"
    lint "plugins/magic/rules"
    lint "plugins/magic/rules-wasm"
    lint "plugins/examples/custom-cards"
    lint "crates/rule-engine/tests/fixtures/wasm_mill_guest"
    lint "plugins/magic/parser"
    exit $bad

# Regenerate the mtds indexes after adding or removing #[atomic_delegates] shells.
[group('dev')]
[doc('Regenerate mtds indexes after adding/removing atomic shells.')]
sync-methods:
    #!/usr/bin/env bash
    set -euo pipefail
    for dir in crates/*/ plugins/magic/*/; do
        if [ -d "${dir}mtds" ]; then
            cargo run --quiet -p verdigris-lint -- --sync-methods --config lele.toml "${dir%/}"
        fi
    done

[group('gate')]
[doc('Run the full workspace test suite (nextest).')]
test: _wasm
    #!/usr/bin/env bash
    set -euo pipefail
    {{ _queue }} cargo nextest run --workspace --tests --all-features --no-run
    # Green runs keep per-test times and the PC's load, to tell a busy PC from a slow test
    load() {
        echo "$1 $(date +%s) workers=$(find /sys/fs/cgroup/user.slice/user-$UID.slice/user@$UID.service/agents.slice -maxdepth 1 -name '*.service' 2>/dev/null | wc -l)"
        grep -H some /proc/pressure/* 2>/dev/null || true
    }
    before=$(load before)
    TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --tests --all-features --no-tests=pass --no-fail-fast
    out=$HOME/.cache/verdigris-suite/$(date +%Y%m%d-%H%M%S)-$$
    mkdir -p "${out%/*}"
    cp target/nextest/default/junit.xml "$out.xml"
    { echo "$before"; load after; } >"$out.load"

[group('gate')]
[doc('Run slow-tagged tests (_slow).')]
slow *FLAGS: _wasm
    TELEGRAM_BOT_TOKEN= TELEGRAM_CHAT_ID= VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --tests --all-features --no-tests=pass --ignore-default-filter -E 'test(/_slow(::|$)/)' {{ FLAGS }}

[group('gate')]
[doc('Everything: fast suite, previews, slow. Pre-push hook.')]
test-all: test previews slow

[group('previews')]
[doc('Render UI previews; PATTERN narrows the test name; --resend re-sends every preview to Telegram.')]
previews PATTERN="" *FLAGS:
    #!/usr/bin/env bash
    set -euo pipefail
    if [[ " {{ FLAGS }} " == *" --resend "* ]]; then export LELE_PREVIEW_RESEND_ALL=1; fi
    LP_NUM_THREADS=4 VK_ICD_FILENAMES={{ _lavapipe }} cargo nextest run --workspace --tests --all-features --no-tests=pass --ignore-default-filter -E 'test(/{{ PATTERN }}.*_(png|scene|mp4)_preview(::|$)/)'

[group('gate')]
[doc('Run the full prek gate on all files (same as CI).')]
check:
    prek run --all-files

[group('gate')]
[doc('Full gate: build, check.')]
ci: build check

[group('gate')]
[doc('Install the prek git hooks (one-time per clone).')]
setup:
    prek install -t pre-commit -t pre-push -t commit-msg

[group('dev')]
[doc('Build the web page and start verdigris-server; prints the link to share.')]
server:
    #!/usr/bin/env bash
    set -euo pipefail
    locked=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | grep '^version' | head -n 1 | cut -d'"' -f2)
    if ! command -v wasm-bindgen >/dev/null 2>&1; then
        echo "wasm-bindgen is missing. Install the version in Cargo.lock with: cargo install wasm-bindgen-cli --version $locked" >&2
        exit 1
    fi
    installed=$(wasm-bindgen --version | awk '{print $2}')
    if [[ "$installed" != "$locked" ]]; then
        echo "wasm-bindgen $installed does not match Cargo.lock ($locked). Install it with: cargo install wasm-bindgen-cli --version $locked" >&2
        exit 1
    fi
    page_dir="$CARGO_TARGET_DIR/release/page"
    wasm_file="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/verdigris_ui.wasm"
    cargo build --release -p verdigris-ui --lib --target wasm32-unknown-unknown
    mkdir -p "$page_dir"
    wasm-bindgen --target web --remove-name-section --out-dir "$page_dir" "$wasm_file"
    if ! cmp -s crates/server/assets/index.html "$page_dir/index.html"; then
        cp crates/server/assets/index.html "$page_dir/index.html"
    fi
    for f in "$page_dir"/*; do
        [[ "$f" == *.gz ]] && continue
        [[ -f "$f" ]] || continue
        [[ "$f" == *.d.ts ]] && continue
        if [[ ! -f "$f.gz" || "$f" -nt "$f.gz" ]]; then
            gzip -9 -c "$f" > "$f.gz.tmp"
            mv "$f.gz.tmp" "$f.gz"
        fi
    done
    cargo build --release -p verdigris-server
    exec "$CARGO_TARGET_DIR/release/verdigris-server"

[doc('commit-msg hook: a commit that changes a real lele.toml must carry a Lele-Config-Request: trailer (the user request it implements).')]
lele-config-guard MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    changed=$(git diff --cached --name-only | grep -E '(^|/)lele\.toml$' | grep -vE '(^|/)(lele-lint-test-crates|rule_examples|interactions|tests/fixtures)/' || true)
    [ -z "$changed" ] && exit 0
    echo "lele.toml changed in this commit:" >&2
    git diff --cached --stat -- $changed >&2
    git diff --cached -- $changed | grep -E '^[+-][^+-]' | grep -E 'level|reason|exempt|path|replaced_by|\[' >&2 || true
    if ! grep -qE '^Lele-Config-Request: .+' "{{ MSG_FILE }}"; then
        echo "lele.toml changed: add a 'Lele-Config-Request: <what the user asked>' trailer. Agents: only when the user asked for this change in this conversation." >&2
        exit 1
    fi

# Reject AI attribution trailers in commit messages (commit-msg hook).
no-coauthor MSG_FILE:
    #!/usr/bin/env bash
    set -euo pipefail
    if grep -qiE '^(Co-Authored-By:|.*Generated with \[?Claude)' "{{ MSG_FILE }}"; then
        echo "Commit message has an AI attribution trailer (Co-Authored-By / Generated with). Remove it." >&2
        exit 1
    fi
