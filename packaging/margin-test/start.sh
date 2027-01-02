#!/bin/sh
cd /mnt/us/extensions/margin-test || exit 1
umask 077
exec >launch.log 2>&1
stop_test() {
    echo "$1"
    if command -v eips >/dev/null 2>&1; then
        eips 1 3 "Margin Test stopped. See launch.log."
    fi
    exit 1
}
arch=$(uname -m)
[ "$arch" = "armv7l" ] || stop_test "This test requires ARMv7 Linux. Detected $arch."
grep -Eq '(^|[[:space:]])(vfpv3|vfpv3d16|vfpv4|neon)([[:space:]]|$)' /proc/cpuinfo || stop_test "Could not confirm ARM hardware floating point support."
[ -x ./margin ] || stop_test "Missing or non-executable file. Copy the entire margin-test folder."
export DISPLAY="${DISPLAY:-:0}"
./margin --home || stop_test "The reader closed before completing its checks. See the previous line."
