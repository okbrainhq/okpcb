#!/usr/bin/env bash
# replay-imix-setup.sh — thin curl runner for the IMIX non-routing setup replay.
#
# This script contains NO design logic, no coordinates, and no hard-coded project
# IDs. It replays fixtures/imix/api-script.jsonl against a running okpcb-api
# server over the public HTTP routes, verifying the manifest/body hashes and
# every recorded `expect_status`. All semantic validation is delegated to the
# Rust harness (`cargo test -p okpcb-api imix_setup_replay`).
#
# Usage:
#   scripts/replay-imix-setup.sh [BASE_URL] [FIXTURES_DIR]
#
# Example:
#   OKPCB_DB=/tmp/imix.sqlite OKPCB_BIND=127.0.0.1:8080 cargo run -p okpcb-api &
#   scripts/replay-imix-setup.sh http://127.0.0.1:8080 fixtures/imix

set -euo pipefail

BASE_URL="${1:-http://127.0.0.1:8080}"
BASE_URL="${BASE_URL%/}"
FIXTURES="${2:-fixtures/imix}"

die() { echo "replay-imix-setup: $*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || die "curl is required"
command -v jq >/dev/null 2>&1 || die "jq is required"
command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required"

SCRIPT="$FIXTURES/api-script.jsonl"
MANIFEST="$FIXTURES/manifest.json"
[ -f "$SCRIPT" ] || die "missing $SCRIPT"
[ -f "$MANIFEST" ] || die "missing $MANIFEST"

# Verify every manifest member's SHA-256.
while read -r rel digest; do
    file="$FIXTURES/$rel"
    [ -f "$file" ] || die "manifest member missing: $rel"
    actual="$(sha256sum "$file" | awk '{print $1}')"
    [ "$actual" = "${digest#sha256:}" ] || die "manifest hash mismatch for $rel"
done < <(jq -r '.files | to_entries[] | "\(.key) \(.value)"' "$MANIFEST")

# Only ${project_id} and ${revision} are substituted (phase7-plan.md §3).
declare -A caps

substitute() {
    local path="$1"
    path="${path//\$\{project_id\}/${caps[project_id]:-}}"
    path="${path//\$\{revision\}/${caps[revision]:-}}"
    case "$path" in
        *'${'*) die "unresolved substitution in path: $path" ;;
    esac
    printf '%s' "$path"
}

line_no=0
while IFS= read -r line; do
    line_no=$((line_no + 1))
    [ -z "$(printf '%s' "$line" | tr -d '[:space:]')" ] && continue

    kind="$(printf '%s' "$line" | jq -r '.kind')"
    case "$kind" in
        meta)
            expected="$(sha256sum "$MANIFEST" | awk '{print $1}')"
            actual="$(printf '%s' "$line" | jq -r '.manifest_sha256')"
            [ "$actual" = "$expected" ] || die "meta manifest_sha256 mismatch"
            ;;
        request|assert)
            id="$(printf '%s' "$line" | jq -r '.id')"
            method="$(printf '%s' "$line" | jq -r '.method')"
            expect="$(printf '%s' "$line" | jq -r '.expect_status')"
            path="$(substitute "$(printf '%s' "$line" | jq -r '.path')")"

            tmp="$(mktemp)"
            body_file="$(printf '%s' "$line" | jq -r '.body_file // empty')"
            if [ -n "$body_file" ]; then
                # Optional body hash check.
                want="$(printf '%s' "$line" | jq -r '.body_sha256 // empty')"
                if [ -n "$want" ]; then
                    got="$(sha256sum "$FIXTURES/$body_file" | awk '{print $1}')"
                    [ "$got" = "${want#sha256:}" ] || die "body hash mismatch for $body_file"
                fi
                code="$(curl -sS -o "$tmp" -w '%{http_code}' -X "$method" \
                    -H 'content-type: application/json' \
                    --data-binary "@$FIXTURES/$body_file" "$BASE_URL$path")"
            else
                body="$(printf '%s' "$line" | jq -c '.body // empty')"
                if [ -n "$body" ]; then
                    code="$(curl -sS -o "$tmp" -w '%{http_code}' -X "$method" \
                        -H 'content-type: application/json' \
                        -d "$body" "$BASE_URL$path")"
                else
                    code="$(curl -sS -o "$tmp" -w '%{http_code}' -X "$method" "$BASE_URL$path")"
                fi
            fi

            [ "$code" = "$expect" ] || die "record $id (line $line_no): HTTP $code != $expect ($(cat "$tmp"))"

            capture="$(printf '%s' "$line" | jq -c '.capture // empty')"
            if [ -n "$capture" ]; then
                for var in $(printf '%s' "$capture" | jq -r 'keys[]'); do
                    ptr="$(printf '%s' "$capture" | jq -r ".[\"$var\"]")"
                    # Convert a JSON pointer like /id or /a/b into a jq path.
                    jq_path="$(printf '%s' "$ptr" | sed 's#^/##; s#/#.#g; s#^#.#')"
                    val="$(jq -r "$jq_path" "$tmp")"
                    caps["$var"]="$val"
                done
            fi
            rm -f "$tmp"
            ;;
        *) die "unknown record kind '$kind' at line $line_no" ;;
    esac
done < "$SCRIPT"

echo "replay complete: project_id=${caps[project_id]:-?} revision=${caps[revision]:-?}"
