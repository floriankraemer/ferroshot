#!/usr/bin/env bash
# Adds the license header to every Rust file that lacks it; --check only reports them.
set -euo pipefail
cd "$(dirname "$0")/.."

author='Florian Krämer'
license='// SPDX-License-Identifier: GPL-3.0-only'
header="// SPDX-FileCopyrightText: $(date +%Y) $author
$license"

has_header() {
    [[ $(sed -n 1p "$1") =~ ^"// SPDX-FileCopyrightText: "[0-9]{4}" $author"$ ]] &&
        [[ $(sed -n 2p "$1") == "$license" ]]
}

add_header() {
    local content
    content=$(cat "$1")
    printf '%s\n\n%s\n' "$header" "$content" >"$1"
}

missing=0
while IFS= read -r file; do
    has_header "$file" && continue
    missing=$((missing + 1))
    if [[ ${1:-} == --check ]]; then
        echo "missing license header: $file"
    else
        add_header "$file"
    fi
done < <(git ls-files --cached --others --exclude-standard '*.rs')

if [[ ${1:-} == --check ]]; then
    ((missing == 0))
else
    echo "added the license header to $missing files"
fi
