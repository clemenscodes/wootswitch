#!/usr/bin/env bash
payload=$(cat)
if ! grep --quiet --extended-regexp 'moon[[:space:]]+ci([[:space:]]|"|$)' <<<"$payload"; then
  exit 0
fi
if grep --quiet --extended-regexp -- '--downstream[= ]deep' <<<"$payload"; then
  if grep --quiet --extended-regexp -- '--include-relations' <<<"$payload"; then
    exit 0
  fi
fi
echo 'moon ci is the gate only as moon ci --downstream deep --include-relations, as docs/GATES.md states.' >&2
echo 'Without --downstream deep moon stops at the direct dependents of a change, and without --include-relations it ignores every task an affected dependency marks, so the tests of the crates a change reaches never run.' >&2
exit 2
