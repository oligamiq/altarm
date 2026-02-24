#!/usr/bin/env bash

if [ $# -lt 1 ]; then
    echo "Usage: $0 <zig-file>"
    exit 1
fi

ZIG_FILE="$1"

# Remove the file extension to get the output binary name
OUT="${ZIG_FILE%.*}"

# Extract only the filename without the path for qemu execution
OUT_FILENAME=$(basename "$OUT")

# Extension unique to the output binary to avoid conflicts
OUT_NAME="__gen_run_zig_${OUT_FILENAME}"

# Capture both stdout and stderr
output=$(zig build-exe "$ZIG_FILE" \
    -target aarch64-linux-musl \
    --name "$OUT_NAME" \
    -OReleaseSmall 2>&1)

status=$?

echo "$output"

if [ $status -ne 0 ]; then
    echo "Compilation failed with status $status"
    exit $status
fi

# qemu-aarch64 の存在確認
if ! command -v qemu-aarch64 &> /dev/null; then
    echo "qemu-aarch64 could not be found. Please install it to run the tests."
    exit 1
fi

qemu_output=$(qemu-aarch64 "$OUT_NAME" "$@" 2>&1)
qemu_status=$?

# Rm the generated binary after execution
rm -f "$OUT_NAME"

echo "$qemu_output"
echo "$qemu_status"

# Check for qemu error message
if echo "$qemu_output" | grep -q "qemu: uncaught target signal"; then
    echo "Execution failed with qemu error"
    exit 1
fi

# Otherwise succeed
exit 0
