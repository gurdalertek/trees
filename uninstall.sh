#!/usr/bin/env bash
# Removes launcher and executable only. Data, source, preferences and build cache are retained.
set -eu
BASE="$HOME/PlantExplorer"
if [[ -L "$HOME/.local/bin/plantexplorer" && "$(readlink "$HOME/.local/bin/plantexplorer")" == "$BASE/bin/plantexplorer" ]]; then rm "$HOME/.local/bin/plantexplorer"; fi
rm -f "$BASE/bin/plantexplorer" "$HOME/.local/share/applications/plantexplorer.desktop" "$HOME/.local/share/icons/hicolor/scalable/apps/plantexplorer.svg"
D="$(xdg-user-dir DESKTOP 2>/dev/null || true)"; if [[ -n "$D" && "$D" != "$HOME" && -f "$D/Plant Explorer.desktop" ]] && grep -Fq "$BASE/bin/plantexplorer" "$D/Plant Explorer.desktop"; then rm "$D/Plant Explorer.desktop"; fi
echo "Application removed. Data, saved plants and source remain under $BASE and ~/.config/plant-explorer."
