#!/bin/sh
# ANIMA Studio — install the `anima` CLI and `anima-bench` from the latest GitHub release.
set -e

REPO="MrFelt0385/anima-studio"
BIN_DIR="${ANIMA_BIN_DIR:-$HOME/.local/bin}"

OS=$(uname -s)
ARCH=$(uname -m)
case "$OS:$ARCH" in
  Darwin:arm64)   TRIPLE="aarch64-apple-darwin" ;;
  Darwin:x86_64)  TRIPLE="x86_64-apple-darwin" ;;
  Linux:x86_64)   TRIPLE="x86_64-unknown-linux-gnu" ;;
  *) echo "anima: no prebuilt archive for $OS $ARCH — build from source: cargo build --release && cp target/release/anima ~/.local/bin/" >&2; exit 1 ;;
esac

URL="https://github.com/$REPO/releases/latest/download/anima-$TRIPLE.tar.gz"
TMP=$(mktemp -d)
echo "→ $URL"
curl -fsSL "$URL" -o "$TMP/anima.tar.gz"
# Somme de contrôle publiée à côté de l'archive (le workflow de release l'écrit).
if curl -fsSL "$URL.sha256" -o "$TMP/anima.sha256" 2>/dev/null; then
  ATTENDU=$(awk '{print $1}' "$TMP/anima.sha256")
  if command -v sha256sum >/dev/null 2>&1; then
    OBTENU=$(sha256sum "$TMP/anima.tar.gz" | awk '{print $1}')
  else
    OBTENU=$(shasum -a 256 "$TMP/anima.tar.gz" | awk '{print $1}')
  fi
  if [ "$ATTENDU" != "$OBTENU" ]; then
    echo "anima: checksum mismatch for $URL" >&2
    exit 1
  fi
  echo "✓ sha256 $OBTENU"
else
  echo "anima: no .sha256 published next to this archive — checksum not verified" >&2
fi
mkdir -p "$BIN_DIR"
tar -xzf "$TMP/anima.tar.gz" -C "$BIN_DIR"
chmod +x "$BIN_DIR/anima" "$BIN_DIR/anima-bench"
rm -rf "$TMP"

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "Note: $BIN_DIR is not in your PATH. Add: export PATH=\"$BIN_DIR:\$PATH\"" ;;
esac

"$BIN_DIR/anima" --version
echo "installed → $BIN_DIR/anima"
