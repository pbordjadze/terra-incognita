#!/usr/bin/env bash
# The standard linters over the whole repository, each with its stock configuration (loosened only where
# a rule is plainly wrong for this code, in the tool's own config file with the reason):
#   rustfmt and clippy (-D warnings)  the toys' workspace (rust-toolchain.toml)
#   ruff                              the Python tools and checks (ruff.toml)
#   ShellCheck                        every shell script
#   actionlint                        the workflows (.github/actionlint.yaml), with shellcheck on their scripts
#   SwiftLint                         the Swift (.swiftlint.yml), when `swiftlint` is on PATH
#   ci/silenced.py                    every lint silenced in the code says why, beside it
#   ci/regressions.py                 lines that would bring back a fixed bug: pipefail, pow of a square, threads on the web
#   tools/toys/ci_plan_test.py        what toys.yml checks and builds for a push, on a made-up repository
#   tools/toys/switches_check.py      every toy on Terra's globe has its rules as switches, and a plan turning one
#   tools/toys/museum_check.py        every toy on Terra's globe has its museum card, with links to the originals
#   tools/toys/coverage_check.py      no region of Terra's globe without a toy, no gap past ci/ceilings/coverage.json
#   tools/toys/notices.py --check     the acknowledgements (data, type, every linked crate's licence) match Cargo.lock
#   tools/toys/voices_check.py        every toy on Terra's globe has its own sound, a plan recording it, and its account
#   tools/toys/styles_check.py        every toy on Terra's globe has its own style from animation's history, and its voices.md row
#   tools/toys/web_access_check.py    the web page's text over the glass reads at 4.5:1 over the brightest toy; the page zooms
#   tools/toys/web_pace_check.cjs     the calm web page draws at most 60 a second on a fast screen, every frame on a slower one
#   ci/ratchet.py                     file length (800), function size and complexity (100, 20; lizard) and the
#                                     Python's types (pyright): what is past a limit may only get better
#
#   bash ci/lint.sh            # everything; the exit status says whether all passed
#   bash ci/lint.sh rust       # one of: rust, python, shell, actions, swift, silenced, switches, ratchet
#   bash ci/lint.sh fix        # rustfmt and ruff's safe fixes in place, then everything
# The versions are pinned: Rust by rust-toolchain.toml, ruff, shellcheck, actionlint, lizard and pyright by
# tools/requirements.txt (python3 -m venv .venv && .venv/bin/pip install -r tools/requirements.txt), SwiftLint
# by SWIFTLINT in lint.yml.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
only="${1:-all}"
failed=()
run() { local name="$1"; shift; echo "== $name"; "$@" || failed+=("$name"); }
want() { [ "$only" = all ] || [ "$only" = fix ] || [ "$only" = "$1" ]; }
[ -d .venv/bin ] && PATH="$PWD/.venv/bin:$PATH"

if [ "$only" = fix ]; then
  (cd toys && cargo fmt --all)
  ruff check --fix .
fi

if want rust; then
  run "rustfmt (toys)" bash -c 'cd toys && cargo fmt --all -- --check'
  run "clippy (toys)" bash -c 'cd toys && cargo clippy --workspace --all-targets -- -D warnings'
  # the phone's shells and the web's build for iOS and wasm32 only (ci/rust.sh aarch64-apple-ios wasm32-unknown-unknown)
  run "clippy (ios)" bash -c 'cd toys && cargo clippy -p toy-kit --target aarch64-apple-ios -- -D warnings'
  run "clippy (web)" bash -c 'cd toys && cargo clippy -p toy-kit --no-default-features --features web --target wasm32-unknown-unknown -- -D warnings &&
    cargo clippy -p terra-web --target wasm32-unknown-unknown -- -D warnings'
fi
if want python; then
  run ruff ruff check .
fi
if [ "$only" = all ] || [ "$only" = fix ] || [ "$only" = silenced ]; then
  run "every silenced lint says why" python3 ci/silenced.py
  run "no fixed bug written again" python3 ci/regressions.py
  run "ci_plan decides as it should" python3 tools/toys/ci_plan_test.py
fi
if [ "$only" = all ] || [ "$only" = fix ] || [ "$only" = switches ]; then
  run "every toy on Terra's globe has switches" python3 tools/toys/switches_check.py
  run "every toy on Terra's globe has its museum card" python3 tools/toys/museum_check.py
  run "every toy for company on Terra's globe wears its mark" python3 tools/toys/company_check.py
  run "the acknowledgements match Cargo.lock" python3 tools/toys/notices.py --check
  run "every toy on Terra's globe has its sound" python3 tools/toys/voices_check.py
  run "no region of Terra's globe left empty" python3 tools/toys/coverage_check.py
  run "every toy on Terra's globe has its own style" python3 tools/toys/styles_check.py
  run "the web page reads over a bright toy and zooms" python3 tools/toys/web_access_check.py
  run "the calm web page keeps to 60 a second on a fast screen, every frame on a slower one" node tools/toys/web_pace_check.cjs
fi
if [ "$only" = all ] || [ "$only" = fix ] || [ "$only" = ratchet ]; then
  run "ratchet: file length, complexity, types" python3 ci/ratchet.py
fi
if want shell; then
  run shellcheck bash -c "git ls-files -z '*.sh' ci/hooks | xargs -0 shellcheck"
fi
if want actions; then
  run actionlint bash -c "actionlint \$(git ls-files '.github/workflows/*.yml')"
fi
if want swift; then
  if command -v swiftlint > /dev/null; then
    run swiftlint swiftlint lint --strict --quiet
  else
    echo "== swiftlint: not on PATH, skipped (lint.yml runs it)"
  fi
fi

if [ ${#failed[@]} -gt 0 ]; then
  echo "lint: failed: ${failed[*]}"
  exit 1
fi
echo "lint: all passed"
