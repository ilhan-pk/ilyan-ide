#!/usr/bin/env bash
# Fetch the Lucide icon pack (online) into assets/icons/.
# Icons are embedded into the binary at compile time (include_bytes!),
# so the IDE works fully offline after this step. CI runs this script
# to guarantee the pack is present and up to date with the pinned repo.
set -euo pipefail

ICONS=(
  folder folder-open folder-plus file file-code file-text file-plus image
  archive play square save search replace plus x trash pencil copy
  download upload terminal sticky-note git-branch hammer wand-sparkles
  settings zap chevron-down chevron-right globe coffee cog braces bug
  refresh-cw check dot package-open book-open keyboard info rotate-ccw
  brackets code-xml app-window layout-grid circle-dot sparkles cpu
  smartphone monitor
)

cd "$(dirname "$0")/.."
mkdir -p assets/icons
BASE="https://raw.githubusercontent.com/lucide-icons/lucide/main/icons"
for name in "${ICONS[@]}"; do
  out="assets/icons/${name}.svg"
  if [ ! -s "$out" ]; then
    echo "Fetching $name.svg"
    curl -fsSL -o "$out" "$BASE/${name}.svg" || echo "WARN: could not fetch $name.svg"
    [ -s "$out" ] || rm -f "$out"
  fi
done
echo "Icons ready: $(find assets/icons -name '*.svg' | wc -l)"
