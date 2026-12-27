#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

maximum_lines=300
has_problem=false

report() {
  echo "$1" >&2
  has_problem=true
}

while read -r file; do
  line_count=$(sed '/^#\[cfg(test)\]/,$d' "$file" | wc -l)
  if [ "$line_count" -gt "$maximum_lines" ]; then
    report "$file has $line_count lines, the maximum is $maximum_lines"
  fi
done < <(git ls-files '*.rs' '*.ts' '*.vue' ':!backend/tests' ':!*.test.ts')

comments=$(git grep -nE '^\s*(//|/\*|<!--)|\s//\s' -- '*.rs' '*.ts' '*.vue' '*.css' || true)
if [ -n "$comments" ]; then
  report "Rename or restructure the code instead of adding comments:
$comments"
fi

if [ "$has_problem" = true ]; then
  exit 1
fi
echo "The code follows the style guide"
