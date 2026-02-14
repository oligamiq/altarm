#!/usr/bin/env bash

if [ $# -lt 1 ]; then
    echo "Usage: $0 <zig-file>"
    exit 1
fi

ZIG_FILE="$1"

zig run "$ZIG_FILE" \
    -target aarch64-linux-musl \
    -OReleaseSmall

status=$?
echo "$status"
# return success
exit 0
