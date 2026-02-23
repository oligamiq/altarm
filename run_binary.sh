#!/usr/bin/env bash

if [ $# -lt 1 ]; then
    echo "Usage: $0 <binary-file>"
    exit 1
fi

BINARY_FILE="$1"

# qemu-aarch64 の存在確認
if ! command -v qemu-aarch64 &> /dev/null; then
    echo "qemu-aarch64 could not be found. Please install it to run the tests."
    exit 1
fi

qemu_output=$(qemu-aarch64 "$BINARY_FILE" "$@" 2>&1)
qemu_status=$?

echo "$qemu_output"
echo "$qemu_status"

# Check for qemu error message
if echo "$qemu_output" | grep -q "qemu: uncaught target signal"; then
    exit 1
fi

# Otherwise succeed
exit 0
