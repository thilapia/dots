#!/usr/bin/env bash
# Tools without a checksum manifest in taiki-e/install-action. Linux x86_64 only.
set -euo pipefail

install_tool() {
  local url=$1 sha=$2 member=$3
  local archive="$RUNNER_TEMP/${url##*/}"
  curl --fail --silent --show-error --location --retry 3 "$url" -o "$archive"
  echo "$sha  $archive" | sha256sum --check
  tar -xzf "$archive" -C "$RUNNER_TEMP" "$member"
  install -Dm755 "$RUNNER_TEMP/$member" "$RUNNER_TEMP/tools/${member##*/}"
}

for tool in "$@"; do
  case "$tool" in
    actionlint)
      install_tool \
        https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz \
        8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8 actionlint
      ;;
    rumdl)
      install_tool \
        https://github.com/rvben/rumdl/releases/download/v0.5.0/rumdl-v0.5.0-x86_64-unknown-linux-gnu.tar.gz \
        f591571e2916a23e4c4b6235d338e4a51b5502fd158c2831cb0dc908cc023f96 rumdl
      ;;
    lychee)
      install_tool \
        https://github.com/lycheeverse/lychee/releases/download/lychee-v0.25.0/lychee-x86_64-unknown-linux-gnu.tar.gz \
        740b9737c542a8fb3f78e1c56542b72963b510c7183c2af15730d6f050d6481f lychee-x86_64-unknown-linux-gnu/lychee
      ;;
    scorecard)
      install_tool \
        https://github.com/ossf/scorecard/releases/download/v5.7.0/scorecard_5.7.0_linux_amd64.tar.gz \
        3b08ec0a8681806c3e744ec9210742a502c7d66f06f25523b70f7128738235d3 scorecard
      ;;
    *) echo "Unknown tool: $tool" >&2; exit 1 ;;
  esac
done

echo "$RUNNER_TEMP/tools" >> "$GITHUB_PATH"
