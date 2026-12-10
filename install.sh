#!/usr/bin/env bash
# Plant Explorer native desktop build for Linux Mint / Ubuntu / Debian.
# Run as your regular user. Only apt uses sudo. No changes to Data Imputer.
set -Eeuo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"
BASE="$HOME/PlantExplorer"
VERSION=0.1.0
mkdir -p "$BASE"/{bin,source,cache,logs,snapshots,licenses} "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
LOG="$BASE/logs/install-v0.1.log"
exec > >(tee -a "$LOG") 2>&1
STAGE=""
cleanup(){ local rc=$?; if [[ -n "$STAGE" && -d "$STAGE" ]]; then rm -rf -- "$STAGE"; fi; if ((rc)); then echo "Installation stopped (exit $rc). See $LOG" >&2; fi; }
trap cleanup EXIT
printf '\nPlant Explorer %s — %s\n' "$VERSION" "$(date -Is)"
if [[ $EUID == 0 ]]; then echo 'Run as ordinary desktop user, not with sudo.'; exit 1; fi
if ! command -v apt-get >/dev/null; then echo 'Installer targets Linux Mint / Ubuntu / Debian.'; exit 1; fi
PKGS=(build-essential pkg-config ca-certificates curl git libgtk-3-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libxcursor-dev libxi-dev libxrandr-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev libegl-dev)
missing=(); for p in "${PKGS[@]}"; do if ! dpkg-query -W -f='${Status}' "$p" 2>/dev/null | grep -qx 'install ok installed'; then missing+=("$p"); fi; done
if ((${#missing[@]})); then sudo apt-get update; sudo apt-get install -y "${missing[@]}"; else echo 'System dependencies already installed.'; fi
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
if ! command -v rustup >/dev/null; then
  if [[ ! -x "$HOME/.cargo/bin/rustc" ]]; then
    t="$(mktemp)"; curl --fail --show-error --silent --location --retry 3 --proto '=https' https://sh.rustup.rs -o "$t"; bash "$t" -y --profile minimal --default-toolchain stable --no-modify-path; rm -f "$t";
  fi
fi
CARGO=(cargo)
if command -v rustup >/dev/null; then
  rustup run stable rustc --version >/dev/null 2>&1 || rustup toolchain install stable --profile minimal
  if [[ "${PLANTEXPLORER_UPDATE_RUST:-0}" == 1 ]]; then rustup update stable; fi
  CARGO=(cargo +stable); rustup run stable rustc --version
else
  rustc --version
fi
"${CARGO[@]}" --version
# Install-time font acquisition. No remotely loaded fonts at runtime.
mkdir -p assets/fonts
FONTS='https://raw.githubusercontent.com/google/fonts/main/ofl/poppins'
for f in Poppins-Regular.ttf Poppins-Medium.ttf Poppins-SemiBold.ttf OFL.txt; do
  if [[ ! -s assets/fonts/$f ]]; then
    # Reuse local Poppins files only if they come from an existing Data Imputer source directory.
    for source in "$HOME/DataImputer/source/v0.4/assets/fonts/$f" "$HOME/Downloads/DataImputer-v0.2/assets/fonts/$f"; do
      if [[ -s "$source" ]]; then cp "$source" "assets/fonts/$f"; break; fi
    done
  fi
  if [[ ! -s assets/fonts/$f ]]; then curl --fail --show-error --silent --location --retry 3 --proto '=https' "$FONTS/$f" -o "assets/fonts/$f.tmp"; mv "assets/fonts/$f.tmp" "assets/fonts/$f"; fi
  if [[ "$f" == *.ttf ]]; then magic="$(od -An -tx1 -N4 "assets/fonts/$f" | tr -d ' \n')"; [[ "$magic" == 00010000 || "$magic" == 4f54544f ]] || { echo "Invalid font $f"; exit 1; }; fi
done
# Get an immutable checkout for all seven files as one consistent snapshot.
STAGE="$(mktemp -d "$BASE/cache/install.XXXXXXXX")"
REPO='https://github.com/bripatch/plant-variety-database.git'
REF="${PLANTEXPLORER_DATA_REF:-main}"
if [[ -n "${PLANTEXPLORER_SOURCE_DATA:-}" ]]; then
  LOCAL="$(realpath "$PLANTEXPLORER_SOURCE_DATA")"
  if [[ -d "$LOCAL/.git" ]]; then
    git clone --quiet --no-local "$LOCAL" "$STAGE/repo"
    git -C "$STAGE/repo" checkout --quiet --detach "${PLANTEXPLORER_DATA_REF:-HEAD}"
    ORIGIN="$STAGE/repo"
    SNAP="$(git -C "$ORIGIN" rev-parse HEAD)"
  else
    ORIGIN="$LOCAL"
    [[ -f "$ORIGIN/LICENSE" && -d "$ORIGIN/data" ]] || { echo 'Local input must be a repository checkout/archive root containing LICENSE and data/.'; exit 1; }
    SNAP="local-$(date +%Y%m%d-%H%M%S)-$$"
  fi
else
  git clone --quiet --depth 1 --branch "$REF" --single-branch "$REPO" "$STAGE/repo"
  ORIGIN="$STAGE/repo"
  SNAP="$(git -C "$ORIGIN" rev-parse HEAD)"
fi
mkdir -p "$STAGE/data"
for f in varieties categories zones planting_calendar companion_plants nutrition sources; do
  [[ -s "$ORIGIN/data/$f.csv" ]] || { echo "Missing upstream data/$f.csv"; exit 1; }
  cp "$ORIGIN/data/$f.csv" "$STAGE/data/$f.csv"
done
cp "$ORIGIN/LICENSE" "$STAGE/data/LICENSE"
if [[ -f "$ORIGIN/README.md" ]]; then cp "$ORIGIN/README.md" "$STAGE/data/UPSTREAM-README.md"; fi
printf 'Wind River Greens Plant Variety Database | CC BY 4.0 | %s | %s\n' "$SNAP" "$REPO" > "$STAGE/data/SNAPSHOT.txt"
(cd "$STAGE/data"; sha256sum ./*.csv > SHA256SUMS)
echo "Data snapshot: $SNAP"
# Use prior lock on repeat installs if present. Never discard a resolved lock silently.
if [[ ! -f Cargo.lock && -f "$BASE/logs/Cargo.lock.v0.1" ]]; then cp "$BASE/logs/Cargo.lock.v0.1" Cargo.lock; fi
if [[ ! -f Cargo.lock ]]; then "${CARGO[@]}" generate-lockfile; fi
cp Cargo.lock "$BASE/logs/Cargo.lock.v0.1"
# Dedicated target directory: no interference with Data Imputer.
export CARGO_TARGET_DIR="$BASE/cache/target"
JOBS="${PLANTEXPLORER_JOBS:-2}"; [[ "$JOBS" =~ ^[1-9][0-9]*$ ]] || { echo 'PLANTEXPLORER_JOBS must be positive.'; exit 1; }
echo 'Running regression tests…'; "${CARGO[@]}" test --release --locked --jobs "$JOBS"
echo 'Building native Rust GUI…'; "${CARGO[@]}" build --release --locked --jobs "$JOBS"
EXE="$CARGO_TARGET_DIR/release/plant-explorer"
[[ -x "$EXE" ]]; "$EXE" --version
# Mandatory real-data test before installing anything new.
"$EXE" --data "$STAGE/data" check-data | tee "$BASE/logs/dataset-validation.json"
"$EXE" --data "$STAGE/data" search '' --trees --limit 5
# Activate validated snapshot. Same commit may already be installed; do not overwrite existing data.
DEST="$BASE/snapshots/$SNAP"
if [[ -d "$DEST" ]]; then
  (cd "$DEST"; sha256sum -c SHA256SUMS)
  cmp "$DEST/SHA256SUMS" "$STAGE/data/SHA256SUMS" || { echo 'Existing snapshot differs from download; refusing to overwrite.'; exit 1; }
else
  mv "$STAGE/data" "$DEST"
fi
if [[ -e "$BASE/data" && ! -L "$BASE/data" ]]; then echo "$BASE/data is a real directory; move it aside before activating the snapshot."; exit 1; fi
# Preserve old executable and snapshot selection if one exists.
if [[ -e "$BASE/bin/plantexplorer" ]]; then cp -p "$BASE/bin/plantexplorer" "$BASE/bin/plantexplorer.previous"; fi
if [[ -L "$BASE/data" ]]; then readlink "$BASE/data" > "$BASE/logs/previous-data-target.txt"; fi
install -m 0755 "$EXE" "$BASE/bin/.plantexplorer.new"
ln -s "$DEST" "$BASE/.data.new.$$"; mv -Tf "$BASE/.data.new.$$" "$BASE/data"
mv -f "$BASE/bin/.plantexplorer.new" "$BASE/bin/plantexplorer"
ln -sfn "$BASE/bin/plantexplorer" "$HOME/.local/bin/plantexplorer"
cp "$DEST/LICENSE" "$BASE/licenses/DATA-LICENSE.txt"
cp assets/fonts/OFL.txt "$BASE/licenses/POPPINS-OFL.txt"
cp THIRD_PARTY.md "$BASE/licenses/THIRD_PARTY.md"
install -m 0644 assets/plant-explorer.svg "$HOME/.local/share/icons/hicolor/scalable/apps/plantexplorer.svg"
cat > "$HOME/.local/share/applications/plantexplorer.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Plant Explorer
Comment=Offline plant variety reference and gardening analytics
Exec="$BASE/bin/plantexplorer"
Icon=plantexplorer
Terminal=false
Categories=Education;Science;Utility;
StartupNotify=true
DESKTOP
chmod 644 "$HOME/.local/share/applications/plantexplorer.desktop"
DESKTOP_DIR="$(xdg-user-dir DESKTOP 2>/dev/null || true)"; if [[ -n "$DESKTOP_DIR" && -d "$DESKTOP_DIR" && "$DESKTOP_DIR" != "$HOME" ]]; then cp "$HOME/.local/share/applications/plantexplorer.desktop" "$DESKTOP_DIR/Plant Explorer.desktop"; chmod +x "$DESKTOP_DIR/Plant Explorer.desktop"; fi
if command -v update-desktop-database >/dev/null; then update-desktop-database "$HOME/.local/share/applications" || true; fi
# Preserve source and the actual lock used to build. Do not copy cached builds or user files.
SRC="$BASE/source/v0.1"
if [[ "$(realpath -m "$SRC")" != "$ROOT" ]]; then mkdir -p "$SRC"; cp -a Cargo.toml Cargo.lock build.rs src tests assets docs install.sh uninstall.sh README.md THIRD_PARTY.md "$SRC/"; fi
if ! printf '%s' "$PATH" | tr ':' '\n' | grep -qx "$HOME/.local/bin"; then echo 'Add ~/.local/bin to PATH for the terminal command.'; fi
printf '\nInstallation complete. Launch: %s\nData snapshot: %s\nLog: %s\n' "$BASE/bin/plantexplorer" "$DEST" "$LOG"
echo 'Terminal: export PATH="$HOME/.local/bin:$PATH"; plantexplorer'
