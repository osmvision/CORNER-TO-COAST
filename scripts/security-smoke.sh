#!/usr/bin/env bash
# Checks the running server's defences. Usage: scripts/security-smoke.sh [base-url]
set -u
BASE="${1:-http://127.0.0.1:3000}"
fail=0
check() { if [ "$2" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1 (got $2, want $3)"; fail=1; fi; }

check "health" "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/healthz")" 200

headers=$(curl -s -D - -o /dev/null "$BASE/")
for h in content-security-policy x-content-type-options x-frame-options referrer-policy strict-transport-security permissions-policy; do
  check "header $h" "$(grep -ci "^$h:" <<<"$headers")" 1
done

check "brotli on pages" "$(curl -s -D - -o /dev/null -H 'Accept-Encoding: br' "$BASE/" | grep -ci '^content-encoding: br')" 1
check "vendor cached" "$(curl -s -D - -o /dev/null "$BASE/vendor/three/three.module.min.js" | grep -ci 'immutable')" 1

check "oversized body refused" "$(head -c 40000 /dev/zero | curl -s -o /dev/null -w '%{http_code}' -X POST --data-binary @- "$BASE/api/anything")" 413

check "unknown route" "$(curl -s -o /dev/null -w '%{http_code}' "$BASE/../../etc/passwd")" 404

codes=$(curl -s --parallel --parallel-max 50 -o /dev/null -w '%{http_code}\n' "$BASE/healthz?[1-600]" | sort | uniq -c)
check "rate limit kicks in" "$(grep -c ' 429' <<<"$codes")" 1

exit $fail
