#!/bin/sh
# Lite scanner entry point: check.sh <path>. Exit 0 no findings, 1 findings, 2 usage error.
if [ "$#" -ne 1 ]; then
    echo "usage: check.sh <path>" >&2
    exit 2
fi
if [ ! -e "$1" ]; then
    echo "error: path does not exist" >&2
    exit 2
fi
dir=$(dirname "$0")
if [ -d "$1" ]; then
    files=$(find "$1" -type f \( -name '*.html' -o -name '*.htm' -o -name '*.vue' -o -name '*.svelte' -o -name '*.cshtml' -o -name '*.j2' -o -name '*.erb' \) | sort)
else
    files=$1
fi
if [ -z "$files" ]; then
    exit 0
fi
found=$(printf '%s\n' "$files" | while read -r file; do
    awk -f "$dir/scan.awk" "$file"
done)
if [ -n "$found" ]; then
    printf '%s\n' "$found"
    exit 1
fi
exit 0
