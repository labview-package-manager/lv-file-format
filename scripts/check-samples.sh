#!/usr/bin/env sh
# Parses every LabVIEW file in the local sample corpus and fails if any file
# does not parse. Local use only: not part of CI, and it never runs LabVIEW.
#
# Usage: scripts/check-samples.sh [directory]
#
# The directory defaults to $LV_SAMPLES_DIR, then to
# .reference-repos/lv-file-format-samples. When the corpus is not present the
# script says so and exits successfully, so a clean checkout is never blocked.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
samples=${1:-${LV_SAMPLES_DIR:-$root/.reference-repos/lv-file-format-samples}}

if [ ! -d "$samples" ]; then
    echo "check-samples: no sample corpus at $samples; skipping"
    exit 0
fi

cd "$root"
cargo run --quiet --locked --example survey -- "$samples" --check > /dev/null
echo "check-samples: all files under $samples parsed"
