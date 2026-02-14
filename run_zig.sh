#!/usr/bin/env bash

if [ $# -lt 1 ]; then
    echo "Usage: $0 <zig-file>"
    exit 1
fi

ZIG_FILE="$1"

# Capture both stdout and stderr
output=$(zig run "$ZIG_FILE" \
    -target aarch64-linux-musl \
    -OReleaseSmall 2>&1)

status=$?

echo "$output"
echo "$status"

# Check for qemu error message
if echo "$output" | grep -q "qemu: uncaught target signal"; then
    exit 1
fi

# Otherwise succeed
exit 0
