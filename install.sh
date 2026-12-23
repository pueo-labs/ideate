#!/bin/sh
# Install the pair only after both downloads verify.
set -eu
case "$(uname -s)" in
  Darwin) os=macos ;;
  Linux) os=linux ;;
  *) echo 'Use install.ps1 for Windows.' >&2; exit 1 ;;
esac
case "$(uname -m)" in
  arm64|aarch64) arch=arm64 ;;
  x86_64|amd64) arch=x86_64 ;;
  *) echo 'Unsupported CPU.' >&2; exit 1 ;;
esac
dest=${IDEATE_BIN:-"$HOME/.local/bin"}
mkdir -p "$dest"
stage=$(mktemp -d "$dest/.ideate.XXXXXXXX")
trap 'rm -f "$stage/ideate" "$stage/ideate-desktop" "$stage/check"; rmdir "$stage"' EXIT
trap 'exit 1' HUP INT TERM
download() {
  if [ -n "${IDEATE_RELEASE_DIR:-}" ]; then
    cp "$IDEATE_RELEASE_DIR/$1" "$2"
  else
    curl --proto '=https' --proto-redir '=https' --retry 2 -fsSL "https://github.com/pueo-labs/ideate/releases/download/v0.1.0/$1" -o "$2"
  fi
}
for name in ideate ideate-desktop; do
  asset=$name-$os-$arch
  download "$asset" "$stage/$name"
  download "$asset.sha256" "$stage/check"
  if command -v sha256sum >/dev/null; then
    actual=$(sha256sum < "$stage/$name")
  else
    actual=$(shasum -a 256 < "$stage/$name")
  fi
  expected=$(awk 'NR==1 {print $1}' "$stage/check")
  [ "${actual%% *}" = "$expected" ] || { echo "Checksum mismatch for $asset" >&2; exit 1; }
  chmod 755 "$stage/$name"
  [ ! -d "$dest/$name" ] || exit 1
done
for name in ideate ideate-desktop; do
  mv -f "$stage/$name" "$dest/$name"
done
printf 'Installed in %s. Run "%s/ideate" review or "%s/ideate-desktop".\n' "$dest" "$dest" "$dest"
case ":$PATH:" in
  *":$dest:"*) ;;
  *) printf 'Add %s to PATH to use the short commands.\n' "$dest" ;;
esac
