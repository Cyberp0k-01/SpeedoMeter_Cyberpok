#!/usr/bin/env bash
set -euo pipefail

# A szkript saját könyvtárát vesszük forrásnak, így bárhonnan indítható.
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

MODS_DIR="$HOME/.local/share/PengVIn/mods"
TARGET_DIR="$MODS_DIR/SpeedoMeter_Cyberpok"

MOD_TOML="$SCRIPT_DIR/mod.toml"
SO_FILE="$SCRIPT_DIR/target/release/libspeedometer_cyberpok.so"

if [ ! -d "$MODS_DIR" ]; then
    echo "Hiba: A mods mappa nem létezik: $MODS_DIR" >&2
    exit 1
fi

if [ ! -f "$MOD_TOML" ]; then
    echo "Hiba: Nem található a mod.toml fájl: $MOD_TOML" >&2
    exit 1
fi

if [ ! -f "$SO_FILE" ]; then
    echo "Hiba: Nem található a lefordított könyvtár: $SO_FILE" >&2
    echo "Tipp: előbb futtasd a 'cargo build --release' parancsot." >&2
    exit 1
fi

if [ ! -d "$TARGET_DIR" ]; then
    echo "Létrehozás: $TARGET_DIR"
    mkdir -p "$TARGET_DIR"
fi

cp -f "$MOD_TOML" "$TARGET_DIR/"
cp -f "$SO_FILE" "$TARGET_DIR/"

echo "Sikeres telepítés ide: $TARGET_DIR"
