#!/usr/bin/env bash
# Usage : ./mktoken.sh <sub> <role>
b64() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }

HEADER=$(printf '{"alg":"RS256","typ":"JWT"}' | b64)
EXP=$(( $(date +%s) + 3600 ))
PAYLOAD=$(printf '{"sub":"%s","role":"%s","exp":%d}' "$1" "$2" "$EXP" | b64)
SIG=$(printf '%s.%s' "$HEADER" "$PAYLOAD" | openssl dgst -sha256 -sign private.pem | b64)

echo "$HEADER.$PAYLOAD.$SIG"