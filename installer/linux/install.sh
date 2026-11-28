#!/usr/bin/env sh
# ============================================================================
# Linguae Magister — Script d'installation & de mise à jour Linux (XDG)
# ============================================================================
# Usage :
#   ./install.sh              Installe Linguae Magister dans ~/.local/bin
#   ./install.sh --update     Met à jour le binaire sans toucher aux données utilisateur
#   ./install.sh --uninstall  Désinstalle le binaire et les raccourcis (conserve database.db)
#   ./install.sh --purge      Désinstalle l'application ET supprime les données personnelles
# ============================================================================

set -eu

APP_SLUG="linguae-magister"
APP_NAME="Linguae Magister"

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

PREFIX_BIN="${XDG_BIN_HOME:-$HOME/.local/bin}"
DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"

DESKTOP_DIR="$DATA_HOME/applications"
ICON_PNG_DIR="$DATA_HOME/icons/hicolor/256x256/apps"
ICON_SVG_DIR="$DATA_HOME/icons/hicolor/scalable/apps"

USER_DATA_DIR="$DATA_HOME/$APP_SLUG"
USER_CONFIG_DIR="$CONFIG_HOME/$APP_SLUG"

MODE="install"
if [ "${1:-}" = "--update" ]; then
    MODE="update"
elif [ "${1:-}" = "--uninstall" ]; then
    MODE="uninstall"
elif [ "${1:-}" = "--purge" ]; then
    MODE="purge"
elif [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
    echo "Usage: $0 [--update | --uninstall | --purge]"
    exit 0
fi

refresh_desktop_caches() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -f -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true
    fi
}

if [ "$MODE" = "uninstall" ] || [ "$MODE" = "purge" ]; then
    rm -f "$PREFIX_BIN/$APP_SLUG"
    rm -f "$DESKTOP_DIR/$APP_SLUG.desktop"
    rm -f "$ICON_PNG_DIR/$APP_SLUG.png"
    rm -f "$ICON_SVG_DIR/$APP_SLUG.svg"
    refresh_desktop_caches
    echo "[OK] $APP_NAME a ete retire de $PREFIX_BIN."

    if [ "$MODE" = "purge" ]; then
        rm -rf "$USER_DATA_DIR" "$USER_CONFIG_DIR"
        echo "[PURGE] Les donnees personnelles ($USER_DATA_DIR) ont ete supprimees."
    else
        echo "[INFO] Vos textes et votre base SQLite ont ete conserves dans : $USER_DATA_DIR"
    fi
    exit 0
fi

# Localiser le binaire compilé (dans le bundle extrait ou dans ../../target/release/)
BIN_SRC=""
if [ -f "$SCRIPT_DIR/$APP_SLUG" ]; then
    BIN_SRC="$SCRIPT_DIR/$APP_SLUG"
elif [ -f "$SCRIPT_DIR/../../target/release/$APP_SLUG" ]; then
    BIN_SRC="$SCRIPT_DIR/../../target/release/$APP_SLUG"
else
    echo "Erreur : binaire '$APP_SLUG' introuvable. Lancez d'abord 'cargo build --release' ou utilisez l'archive officielle." >&2
    exit 1
fi

mkdir -p "$PREFIX_BIN" "$DESKTOP_DIR" "$ICON_PNG_DIR" "$ICON_SVG_DIR" "$USER_DATA_DIR" "$USER_CONFIG_DIR"

# Remplacement atomique du binaire (évite "Text file busy" si l'application tourne encore)
TMP_BIN="$PREFIX_BIN/.$APP_SLUG.new.$$"
cp "$BIN_SRC" "$TMP_BIN"
chmod 0755 "$TMP_BIN"
mv -f "$TMP_BIN" "$PREFIX_BIN/$APP_SLUG"

# Installer les icônes si présentes dans le bundle ou le dépôt
if [ -f "$SCRIPT_DIR/sigillum_aldinum.png" ]; then
    cp "$SCRIPT_DIR/sigillum_aldinum.png" "$ICON_PNG_DIR/$APP_SLUG.png"
elif [ -f "$SCRIPT_DIR/../../assets/logos/sigillum_aldinum.png" ]; then
    cp "$SCRIPT_DIR/../../assets/logos/sigillum_aldinum.png" "$ICON_PNG_DIR/$APP_SLUG.png"
fi

if [ -f "$SCRIPT_DIR/sigillum_mini.svg" ]; then
    cp "$SCRIPT_DIR/sigillum_mini.svg" "$ICON_SVG_DIR/$APP_SLUG.svg"
elif [ -f "$SCRIPT_DIR/../../assets/logos/sigillum_mini.svg" ]; then
    cp "$SCRIPT_DIR/../../assets/logos/sigillum_mini.svg" "$ICON_SVG_DIR/$APP_SLUG.svg"
fi

# Générer le lanceur .desktop avec le chemin exact vers l'exécutable utilisateur
cat > "$DESKTOP_DIR/$APP_SLUG.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Linguae Magister
GenericName=Schola Linguarum Antiquarum
Comment=Apprentissage immersif du latin et du grec ancien par lecture interlineaire
Exec=$PREFIX_BIN/$APP_SLUG
Icon=$APP_SLUG
Terminal=false
Categories=Education;Languages;Literature;
Keywords=Latin;Greek;Interlinear;Leitner;Fasti;
StartupWMClass=linguae-magister
EOF

chmod 0644 "$DESKTOP_DIR/$APP_SLUG.desktop"
refresh_desktop_caches

if [ "$MODE" = "update" ]; then
    echo "[OK] $APP_NAME mis a jour avec succes dans $PREFIX_BIN/$APP_SLUG."
    echo "[INFO] Base de donnees conservee intacte : $USER_DATA_DIR/database.db"
else
    echo "[OK] $APP_NAME installe dans $PREFIX_BIN/$APP_SLUG."
    echo "[INFO] Dossier des donnees utilisateur : $USER_DATA_DIR"
    case ":${PATH:-}:" in
        *":$PREFIX_BIN:"*) ;;
        *)
            echo "[NOTE] Ajoutez $PREFIX_BIN a votre PATH si necessaire :"
            echo "       export PATH=\"\$HOME/.local/bin:\$PATH\""
            ;;
    esac
fi
