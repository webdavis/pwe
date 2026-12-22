#!/usr/bin/env bash

set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
scratch="$(mktemp -d)"
export XDG_STATE_HOME="$scratch/state"
work="$scratch/work"
pwe="$repo/target/debug/pwe"

fail() {
  echo "e2e: $1" >&2
  echo "e2e: left for inspection: $scratch" >&2
  exit 1
}

cargo build --quiet --manifest-path "$repo/Cargo.toml"

mkdir -p "$work"
git -C "$work" init --quiet

"$pwe" service run 2>"$scratch/service.log" &
service=$!
trap 'kill "$service" 2>/dev/null || true' EXIT

(cd "$work" && omp --print --no-extensions \
  --extension "$repo/extensions/omp/src/index.ts" \
  --model anthropic/claude-haiku-5-5 \
  "Run the command: git status. Then reply with the single word done." \
  >"$scratch/omp.log" 2>&1) || fail "omp did not finish: see $scratch/omp.log"

sleep 3

listed="$(cd "$work" && "$pwe" env list --output json)" || fail "pwe env list failed: $listed"
history="$(cd "$work" && "$pwe" env history --output json)" || fail "pwe env history failed"

jq -e '.failures == []' <<<"$listed" >/dev/null || fail "pwe env list reported failures: $listed"

jq -e '[.facts[] | select(.subject.type == "session" and .key == "session.state" and .value == "ended")] | length == 1' \
  <<<"$listed" >/dev/null || fail "no session listed as ended: $listed"

jq -e '[.history[] | select(.key == "agent.tool_call" and .value.command == "git status" and .value.event == "tool_execution_start")] | length >= 1' \
  <<<"$history" >/dev/null || fail "the history has no running git status: $history"

jq -e '[.history[] | select(.key == "agent.tool_call" and .value.event == "tool_execution_end" and .value.failed != "true")] | length >= 1' \
  <<<"$history" >/dev/null || fail "the history has no finished tool call: $history"

jq -e '[.history[] | select(.key == "agent.report") | .value.event] | index("agent_start") != null' \
  <<<"$history" >/dev/null || fail "the history never shows the agent starting: $history"

if grep -q '"event":"usage"' "$XDG_STATE_HOME"/pwe/journal/*.jsonl; then
  jq -e '[.facts[] | select(.subject.type == "account" and (.key | startswith("quota.")))] | length >= 1' \
    <<<"$listed" >/dev/null || fail "omp reported usage but no quota is listed: $listed"
  quota="and the quota omp reported is listed"
else
  quota="omp reported no usage, so no quota was checked"
fi

[ ! -s "$scratch/service.log" ] || fail "the service reported: $(cat "$scratch/service.log")"

echo "e2e: omp reported, the service saved, pwe env list and history answered; $quota"
