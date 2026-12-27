#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -m)" == x86_64 ]] || { echo "x86_64 build required" >&2; exit 1; }
command -v appimagetool >/dev/null || { echo "Install appimagetool first" >&2; exit 1; }
cargo build --release --locked
root="$(pwd)"
mkdir -p dist
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
app="$stage/Tiltbit.AppDir"
mkdir -p "$app/usr/bin" "$app/usr/lib" "$app/usr/share/applications" "$app/usr/share/icons/hicolor/scalable/apps" "$app/usr/share/licenses/tiltbit"
cp target/release/tiltbit "$app/usr/bin/"
sdl="$(ldconfig -p | awk '/libSDL2-2.0.so.0 .*x86-64/ && !found {print $NF; found=1}')"
[[ -n "$sdl" ]] || { echo "SDL2 runtime not found" >&2; exit 1; }
cp -L "$sdl" "$app/usr/lib/libSDL2-2.0.so.0"
cp packaging/tiltbit.desktop "$app/"
cp packaging/tiltbit.desktop "$app/usr/share/applications/"
cp packaging/tiltbit.svg "$app/"
cp packaging/tiltbit.svg "$app/usr/share/icons/hicolor/scalable/apps/"
cp LICENSE licenses/DejaVu.txt "$app/usr/share/licenses/tiltbit/"
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$HERE/usr/bin/tiltbit" "$@"
RUN
chmod +x "$app/AppRun"
ARCH=x86_64 appimagetool "$app" "$root/dist/Tiltbit-x86_64.AppImage"
