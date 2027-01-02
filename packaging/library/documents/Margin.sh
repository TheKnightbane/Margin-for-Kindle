#!/bin/sh
# Margin
# Both the Library and KUAL use this same launcher.
if [ ! -r /mnt/us/extensions/margin/start.sh ]; then
    echo "Margin is missing. Extract the full Kindle ZIP beside documents."
    exit 1
fi
exec /bin/sh /mnt/us/extensions/margin/start.sh
