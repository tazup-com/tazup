#!/usr/bin/env bash
# Post-merge / pre-gate check: every headline harness against its declared bar.
# Exits non-zero on any regression. Run from the repo root on a clean checkout:
#   scripts/gate.sh
# Bars come from docs/*-tests.md; raising a bar is a reviewed change to this file.
set -u
cd "$(dirname "$0")/.."
command -v cargo >/dev/null 2>&1 || { echo "FAIL  cargo not found on PATH: no data, no gate"; echo "== GATE FAIL"; exit 1; }
command -v rustc >/dev/null 2>&1 || { echo "FAIL  rustc not found on PATH: no data, no gate"; echo "== GATE FAIL"; exit 1; }
fail=0
declare -A S   # measured values published as /status scores (docs/scores.json)
row() { # name, got, op, want. An empty or non-numeric reading is a FAIL, never a PASS.
  local ok=0
  if [ -z "$2" ]; then printf "FAIL  %-34s %8s  (%s %s)\n" "$1" "(none)" "$3" "$4"; fail=1; return; fi
  case "$3" in
    ge) awk -v g="$2" -v w="$4" 'BEGIN{exit !(g+0 >= w+0)}' && ok=1 ;;
    le) awk -v g="$2" -v w="$4" 'BEGIN{exit !(g+0 <= w+0)}' && ok=1 ;;
    eq) [ "$2" = "$4" ] && ok=1 ;;
  esac
  if [ $ok = 1 ]; then printf "PASS  %-34s %8s  (%s %s)\n" "$1" "$2" "$3" "$4"
  else printf "FAIL  %-34s %8s  (%s %s)\n" "$1" "$2" "$3" "$4"; fail=1; fi
}
ex() { cargo run -q --release -p "$1" --example "$2" 2>/dev/null; }
num() { grep -oE "$1" | head -1 | grep -oE '[0-9.]+$'; }

echo "== building"
cargo build -q --release --workspace --examples 2>&1 | grep -E "^error" && { echo "FAIL build"; exit 1; }

t=$(cargo test -q --release --workspace 2>&1 | grep -E "^test result")
row "workspace test suites run" "$(echo "$t" | grep -c 'test result' | awk '$1>0')" ge 1
row "workspace tests failed" "$( [ -n "$t" ] && echo "$t" | awk '{f+=$6} END{print f+0}')" eq 0
b=$(cargo test -q --release -p tazup-agent --test budgets -- --test-threads=1 2>&1 | grep -oE "[0-9]+ passed" | grep -oE "[0-9]+")
row "agent budget bars B1-B6 (docs/node-budgets-design.md)" "$b" ge 6
m3=$(cargo test -q --release -p tazup-teacher --test sandbox 2>&1 | grep -oE "[0-9]+ passed" | grep -oE "[0-9]+")
row "M3 sandbox bars S1-S6 (docs/m3-sandbox-design.md)" "$m3" ge 6
m3o=$(TAZUP_SANDBOX_WRAPPER="$PWD/target/release/tazup-jail" cargo test -q --release -p tazup-teacher --lib m3_sandbox -- --ignored 2>&1 | grep -oE "[0-9]+ passed" | grep -oE "[0-9]+")
row "M3 S7: m3_sandbox_network_and_files via tazup-jail" "$m3o" eq 1

o=$(ex tazup-core hello_world);         row "hello_world" "$(echo "$o" | num 'SCORE [0-9]+')" ge 15
S[hello_world]="$(echo "$o" | grep -oE 'SCORE [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
for h in brain_quality brain_quality_fresh; do
  o=$(ex tazup-core $h)
  row "$h bars passing" "$(echo "$o" | grep -c ' PASS$')" ge 10
  if [ $h = brain_quality ]; then
    S[brain_quality_bars]="$(echo "$o" | grep -c ' PASS$')/10"
    S[paraphrase]="$(echo "$o" | grep -oE 'paraphrase-qa: [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
  fi
done
o=$(ex tazup-core cue_gating | grep WORST)
for p in "who am i" "tell me my name" "do you know my name" "what is my name" "thing-is-what" "person-called"; do
  row "cue_gating worst: $p" "$(echo "$o" | grep -oE "$p=[0-9]+" | grep -oE '[0-9]+$')" ge 18
done
o=$(ex tazup-core preschool);           row "preschool (first-answer)" "$(echo "$o" | num 'preschool [0-9]+')" ge 4
S[preschool]="$(echo "$o" | grep -oE 'preschool [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
o=$(ex tazup-core retention)
row "retention W2 flips" "$(echo "$o" | num 'W2 flips [0-9]+')" ge 3
row "retention W3 retained" "$(echo "$o" | num 'W3 retained [0-9]+')" ge 8
row "retention hello-after" "$(echo "$o" | num 'hello-after [0-9]+')" ge 5
o=$(ex tazup-core rust_small)
row "rust_small S-exact" "$(echo "$o" | num 'S-exact [0-9]+')" ge 8
S[small_programs]="$(echo "$o" | grep -oE 'S-exact [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
S[small_rustc]="$(echo "$o" | grep -oE 'S-rustc [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
row "rust_small S-rustc" "$(echo "$o" | num 'S-rustc [0-9]+')" ge 4
row "rust_small F-shared" "$(echo "$o" | num 'shared-brain [0-9]+')" ge 8
o=$(ex tazup-core rust_fresh);          row "rust_fresh" "$(echo "$o" | num 'fresh exact [0-9]+')" ge 8
S[rust_fresh]="$(echo "$o" | grep -oE 'fresh exact [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
o=$(ex tazup-core rust_completion)
row "rust_completion" "$(echo "$o" | num 'exact [0-9]+')" ge 8
S[rust_completion]="$(echo "$o" | grep -oE '^exact [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
S[rustc_hello]="$( [ "$(echo "$o" | grep -c 'rustc: compiled.*PASS')" = 1 ] && echo PASS || echo FAIL)"
row "rustc hello world" "$(echo "$o" | grep -c 'rustc: compiled.*PASS')" eq 1
row "held-out surprise (bits/char)" "$(echo "$o" | num 'surprise held-out english: [0-9.]+')" le 5.4422
o=$(cargo run -q --release -p tazup-teacher -- local tasks/rust 1 5 2>&1 >/dev/null | tail -1)
row "teacher local budget 5" "$(echo "$o" | num 'summary: [0-9]+')" ge 6
o=$(cargo run -q --release -p tazup-teacher -- local tasks/rust 1 3 2>&1 >/dev/null | tail -1)
row "teacher Set S budget 3" "$(echo "$o" | num 'summary: [0-9]+')" ge 5
S[teacher_budget3]="$(echo "$o" | grep -oE 'summary: [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
o=$(cargo run -q --release -p tazup-teacher -- local tasks/rust-heldout 1 3 2>&1 >/dev/null | tail -1)
row "teacher held-out budget 3" "$(echo "$o" | num 'summary: [0-9]+')" ge 4
S[teacher_heldout_budget3]="$(echo "$o" | grep -oE 'summary: [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
row "API: /test/run present" "$(grep -c '"/test/run"' crates/api/src/main.rs)" ge 1
o=$(ex tazup-core rust_alphabet)
row "rust_alphabet exact (through %)" "$(echo "$o" | num 'alphabet exact [0-9]+')" ge 3
row "fizzbuzz rustc" "$(echo "$o" | num 'fizz rustc [0-9]+')" eq 1
S[fizzbuzz_rustc]="$( [ "$(echo "$o" | num 'fizz rustc [0-9]+')" = 1 ] && echo PASS || echo FAIL)"
o=$(ex tazup-core rust_capitals)
row "rust_capitals exact (Vec/String/...)" "$(echo "$o" | num 'capitals exact [0-9]+')" ge 8
S[rust_capitals]="$(echo "$o" | grep -oE 'capitals exact [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
S[capitals_rustc]="$(echo "$o" | grep -oE 'capitals rustc [0-9]+/[0-9]+' | grep -oE '[0-9]+/[0-9]+')"
row "rust_capitals rustc" "$(echo "$o" | num 'capitals rustc [0-9]+')" ge 4
o=$(TAZUP_CAPS=1 cargo run -q --release -p tazup-core --example brain_quality 2>/dev/null)
row "brain_quality capitalised bars" "$(echo "$o" | grep -c ' PASS$')" ge 10

# Published scores: /status serves docs/scores.json; it must equal what this run measured.
keys="brain_quality_bars paraphrase hello_world preschool rust_completion rust_fresh small_programs small_rustc rustc_hello fizzbuzz_rustc rust_capitals capitals_rustc teacher_budget3 teacher_heldout_budget3"
measured=""; for k in $keys; do measured="$measured,\"$k\":\"${S[$k]:-}\""; done
if [ "${1:-}" = "--write-scores" ]; then
  if [ $fail = 0 ]; then printf '{"updated":"%s"%s}\n' "$(date -u +%Y-%m-%d)" "$measured" > docs/scores.json; echo "wrote docs/scores.json"
  else echo "not writing docs/scores.json: gate failed"; fi
fi
published=$(sed -E 's/^\{"updated":"[^"]*"//; s/\}$//' docs/scores.json 2>/dev/null | tr -d '\n')
row "published scores match measured" "$( [ -n "$published" ] && [ "$published" = "$measured" ] && echo 1 || echo 0)" eq 1
[ "$published" = "$measured" ] || { echo "   published: {${published#,}}"; echo "   measured:  {${measured#,}}"; }

echo "== $( [ $fail = 0 ] && echo 'GATE PASS' || echo 'GATE FAIL' )"
exit $fail
