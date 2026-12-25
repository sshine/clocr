#!/usr/bin/env bash
# Compare clocr's default cloc-accounting totals against the local cloc 2.x.
set -euo pipefail

dir=${1:?usage: compare-cloc.sh <directory>}
clocr=${CLOCR:-./target/release/clocr}

if [ ! -x "$clocr" ]; then
    echo "clocr binary not found at $clocr; run 'just build' first" >&2
    exit 1
fi

cloc_totals=$(
    cloc --csv --quiet "$dir" | awk -F, '
        NR > 1 {
            lang = $2; gsub(/"/, "", lang)
            if (lang == "SUM") next
            files += $1
            blank += $3
            comment += $4
            code += $5
        }
        END { printf "%d %d %d %d", files, blank, comment, code }
    '
)

clocr_totals=$(
    "$clocr" --top 0 "$dir" | awk '
        /^Total/ {
            code = $(NF - 1); comment = $(NF - 2); blank = $(NF - 3)
            files = $2
            gsub(/,/, "", files); gsub(/,/, "", blank)
            gsub(/,/, "", comment); gsub(/,/, "", code)
            printf "%d %d %d %d", files, blank, comment, code
        }
    '
)

read -r cloc_files cloc_blank cloc_comment cloc_code <<<"$cloc_totals"
read -r clocr_files clocr_blank clocr_comment clocr_code <<<"$clocr_totals"

printf '%-10s %8s %8s %8s %8s\n' tool files blank comment code
printf '%-10s %8d %8d %8d %8d\n' cloc "$cloc_files" "$cloc_blank" "$cloc_comment" "$cloc_code"
printf '%-10s %8d %8d %8d %8d\n' clocr "$clocr_files" "$clocr_blank" "$clocr_comment" "$clocr_code"

if [ "$cloc_totals" = "$clocr_totals" ]; then
    echo "totals match"
else
    echo "totals differ (clocr may use a different language catalogue or comment filter)" >&2
    exit 1
fi
