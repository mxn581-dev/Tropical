#!/bin/sh
# Install for this user only. A same-directory hard link makes publication
# atomic and refuses to replace a concurrently created file.
set -eu
cd "$(dirname "$0")"
case "${1-}" in
  '') cargo build --release --locked ;;
  --from-release) ;;
  *) echo 'Usage: ./install.sh [--from-release]' >&2; exit 2 ;;
esac
source_binary=${CARGO_TARGET_DIR:-target}/release/tropical
test -x "$source_binary" || { echo 'Missing release binary' >&2; exit 1; }
dir=${TROPICAL_BIN_DIR:-"$HOME/.local/bin"}
case "$dir" in /*) ;; *) echo 'Expected an absolute installation directory' >&2; exit 1 ;; esac
dest="$dir/tropical"
mkdir -p "$dir"
if [ -L "$dest" ] || [ -e "$dest" ]; then
  if [ ! -L "$dest" ] && [ -f "$dest" ] && [ -x "$dest" ] && cmp -s "$source_binary" "$dest"; then
    echo "Already installed at $dest"
    exit 0
  fi
  echo "Refusing to replace $dest" >&2
  exit 1
fi
tmp=$(mktemp "$dir/.tropical.XXXXXXXX")
trap 'rm -f "$tmp"' EXIT
cat "$source_binary" > "$tmp"
chmod 755 "$tmp"
ln "$tmp" "$dest"
echo "Installed $dest"
case ":${PATH-}:" in
  *:"$dir":*) ;;
  *) echo "Add $dir to PATH to launch tropical by name." ;;
esac
