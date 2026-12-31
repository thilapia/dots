#!/usr/bin/env bash
set -euo pipefail

number='(0|[1-9][0-9]*)'
pattern="^v${number}[.]${number}[.]${number}(-(alpha|beta)[.]${number})?$"

if [[ ! $GITHUB_REF_NAME =~ $pattern ]]; then
  echo "Expected vMAJOR.MINOR.PATCH with an optional -alpha.N or -beta.N suffix."
  exit 1
fi

if [[ $(git cat-file -t "$GITHUB_REF") != tag ]]; then
  echo "Release tags must be annotated."
  exit 1
fi

cargo metadata --locked --no-deps --format-version 1 |
  jq -e --arg version "${GITHUB_REF_NAME#v}" \
    'any(.packages[]; .name == "dots" and .version == $version)' >/dev/null ||
  { echo "The tag must match the dots package version."; exit 1; }
