#!/usr/bin/env bash
# Tests of scripts/compare-performance.py's stage gates: synthetic profile summaries (the shape
# OMSI_PROFILE_JSON writes) for a base and a candidate, checked by the real script.
#
#   scripts/compare-performance-test.sh
#
# Covers: a candidate no slower anywhere passes; a CPU stage or a GPU pass grown past
# --fail-stage-ms fails; --fail-stage-percent fails a slowed stage over the floor and leaves a
# tiny one alone; --fail-cpu-percent fails more CPU time a frame; the report lists GPU passes.
# Needs bash and python3. Exits 0 when every case passed.
set -uo pipefail

repo="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
script="$repo/scripts/compare-performance.py"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fails=0

# summary FILE SIM_MS SHADOW_GPU_MS TINY_MS CPU_MS
summary() {
  cat >"$1" <<JSON
{"schema_version": 1, "summary": {
  "average_fps": 100.0, "p50_ms": 10.0, "p95_ms": 12.0, "p99_ms": 14.0, "worst_frame_ms": 20.0,
  "stage_average_ms": {"sim": $2, "render.cull": 1.0, "tiny": $4},
  "gpu_pass_ms": {"shadow": $3, "main": 4.0},
  "cpu_ms_per_frame": $5, "main_thread_cpu_ms_per_frame": 8.0, "cores_busy": 1.5}}
JSON
}

# check NAME WANT_EXIT ARGS...
check() {
  local name="$1" want="$2"
  shift 2
  python3 "$script" "$work/base.json" "$work/cand.json" "$@" >"$work/out" 2>&1
  local got=$?
  if [ "$got" -ne "$want" ]; then
    echo "FAIL $name: exit $got, wanted $want"
    cat "$work/out"
    fails=$((fails + 1))
  else
    echo "ok   $name"
  fi
}

summary "$work/base.json" 5.0 3.0 0.05 12.0

summary "$work/cand.json" 4.5 2.8 0.05 11.0
check "faster everywhere passes" 0 --fail-stage-ms 0.25 --fail-stage-percent 5 --fail-cpu-percent 2
grep -q "| \`shadow\` |" "$work/out" || { echo "FAIL report has no GPU pass"; fails=$((fails + 1)); }

summary "$work/cand.json" 5.8 3.0 0.05 12.0
check "5 ms stage grown to 5.8 fails" 1 --fail-stage-ms 0.25
grep -q "stage sim" "$work/out" || { echo "FAIL the slowed stage is not named"; fails=$((fails + 1)); }

summary "$work/cand.json" 5.0 3.6 0.05 12.0
check "slower GPU pass fails" 1 --fail-stage-ms 0.25

summary "$work/cand.json" 5.0 3.0 0.09 12.0
check "tiny stage under the floor is noise" 0 --fail-stage-percent 10 --stage-floor-ms 0.5
check "same tiny stage over the floor fails" 1 --fail-stage-percent 10 --stage-floor-ms 0.01

summary "$work/cand.json" 5.0 3.0 0.05 13.0
check "more CPU a frame fails" 1 --fail-cpu-percent 5
check "no gate, no failure" 0

if [ "$fails" -ne 0 ]; then
  echo "$fails case(s) failed"
  exit 1
fi
echo "all compare-performance cases passed"
