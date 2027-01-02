#!/bin/sh
cd /mnt/us/extensions/margin || exit 1
umask 077
export DISPLAY="${DISPLAY:-:0}"
fail() {
    printf '%s\n' "$1" >>launch.log
    if command -v eips >/dev/null 2>&1; then
        eips 1 3 "$1" || :
    else
        printf '%s\n' "$1"
    fi
    exit 1
}
# Do not launch over an existing startup session.
if command -v pidof >/dev/null 2>&1 && pidof margin >/dev/null 2>&1; then
    exit 0
fi
: > launch.log
[ "$(uname -m)" = armv7l ] || fail "Margin needs an ARMv7 Kindle."
grep -Eq '(^|[[:space:]])(vfpv3|vfpv3d16|vfpv4|neon)([[:space:]]|$)' /proc/cpuinfo || fail "Margin needs ARM floating point support."
[ -x ./margin ] || fail "Margin app missing. Check the ZIP."
./margin --home >>launch.log 2>&1 || fail "Margin stopped. Check launch.log."
