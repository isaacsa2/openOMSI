#!/usr/bin/env bash
set -uo pipefail

file=$1
if output=$(rustfmt --check --files-with-diff -- "$file"); then
    echo "$file is properly formatted. No further action needed."
else
    if grep -Fxq -- "$file" <<< "$output"; then
        echo "$file is not formatted properly."
        # Print the exact correction expected by rustfmt to speed up PR repair.
        formatted=$(mktemp)
        rustfmt --emit stdout -- "$file" > "$formatted" 2>/dev/null || true
        diff -u -- "$file" "$formatted" || true
        rm -f "$formatted"
        exit 1
    else
        echo "$file is properly formatted, although its children are not. Skipping."
    fi
fi