#!/usr/bin/env sh
# ============================================================================
# Linguae Magister — Création de l'archive de distribution Linux (.tar.gz)
# ============================================================================
# Usage :
#   sh ./installer/linux/package-linux.sh
#
# Produit dans ./dist/ :
#   - linguae-magister-v<version>-linux-x86_64.tar.gz
#   - SHA256SUMS.txt
# ============================================================================

set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)
cd "$REPO_ROOT"

VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
if [ -z "$VERSION" ]; then
    echo "Erreur : impossible d'extraire la version depuis Cargo.toml" >&2
    exit 1
fi

echo "==> Compilation de Linguae Magister v$VERSION (release)..."
cargo build -p magister-app --release

BIN_PATH="$REPO_ROOT/target/release/linguae-magister"
if [ ! -f "$BIN_PATH" ]; then
    echo "Erreur : binaire introuvable dans $BIN_PATH" >&2
    exit 1
fi

DIST_DIR="$REPO_ROOT/dist"
STAGE_NAME="linguae-magister-v$VERSION-linux-x86_64"
STAGE_DIR="$DIST_DIR/$STAGE_NAME"

rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR"

cp "$BIN_PATH" "$STAGE_DIR/linguae-magister"
chmod 0755 "$STAGE_DIR/linguae-magister"

cp "$SCRIPT_DIR/install.sh" "$STAGE_DIR/install.sh"
chmod 0755 "$STAGE_DIR/install.sh"

cp "$REPO_ROOT/assets/logos/sigillum_aldinum.png" "$STAGE_DIR/sigillum_aldinum.png"
cp "$REPO_ROOT/assets/logos/sigillum_mini.svg" "$STAGE_DIR/sigillum_mini.svg"
cp "$REPO_ROOT/README.md" "$STAGE_DIR/README.md"

ARCHIVE_NAME="$STAGE_NAME.tar.gz"
tar -C "$DIST_DIR" -czf "$DIST_DIR/$ARCHIVE_NAME" "$STAGE_NAME"
rm -rf "$STAGE_DIR"

(
    cd "$DIST_DIR"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$ARCHIVE_NAME" > "SHA256SUMS.txt"
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$ARCHIVE_NAME" > "SHA256SUMS.txt"
    fi
)

echo "==> Archive Linux prete : dist/$ARCHIVE_NAME"
cat "$DIST_DIR/SHA256SUMS.txt"
