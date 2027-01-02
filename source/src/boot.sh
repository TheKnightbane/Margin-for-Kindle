set -eu
PATH=/usr/sbin:/usr/bin:/sbin:/bin
export PATH
cd /mnt/us/extensions/margin || exit 10
job=/etc/upstart/margin.conf
if [ "$1" = disable ]; then
    rm -f start-on-boot || exit 11
    [ -e "$job" ] || exit 0
fi
[ "$(id -u)" = 0 ] && [ "$(uname -m)" = armv7l ] || exit 12
command -v mntroot >/dev/null || exit 12
[ ! -L "$job" ] || exit 13
if [ -e "$job" ]; then
    grep -qx '# Margin PW5 v1' "$job" || exit 13
fi
if [ "$1" = enable ]; then
    grep -qx 'start on framework_ready' /etc/upstart/bridge.conf || exit 14
    [ -x ./margin ] && [ ! -L ./margin ] || exit 15
    hash=$(sha256sum ./margin) || exit 15
    hash=${hash%% *}
    printf '%s\n' "$hash" | grep -Eq '^[0-9a-f]{64}$' || exit 15
    rm -f start-on-boot boot-pending || exit 11
elif [ "$1" != disable ]; then exit 16
fi
readonly_root() { awk '$2=="/" && $4 ~ /^ro(,|$)/ {ok=1} END {exit !ok}' /proc/mounts; }
readonly_root || exit 17
tmp=/etc/upstart/.margin.$$
restore(){
    trap - EXIT HUP INT TERM
    rm -f "$tmp" || :
    sync
    mntroot ro >/dev/null && readonly_root || exit 19
}
trap restore EXIT
trap 'exit 18' HUP INT TERM
mntroot rw >/dev/null || exit 18
if [ "$1" = enable ]; then
    umask 022
    cat >"$tmp" <<'JOB'
# Margin PW5 v1
start on framework_ready
stop on stopping framework
script
    cd /mnt/us/extensions/margin || exit 0
    [ -f start-on-boot ] && [ ! -e boot-pending ] || exit 0
    [ -x ./margin ] && [ ! -L ./margin ] || exit 0
JOB
    printf '    echo "%s  ./margin" | sha256sum -c - >/dev/null || exit 0\n' "$hash" >>"$tmp"
    cat >>"$tmp" <<'JOB'
    touch boot-pending || exit 0
    export DISPLAY=:0.0 MARGIN_BOOT=1
    exec ./margin --home > /dev/null 2>&1
end script
JOB
    mv "$tmp" "$job" || exit 18
else
    rm "$job" || exit 18
fi
restore
if [ "$1" = enable ]; then touch start-on-boot || exit 11; fi
sync
