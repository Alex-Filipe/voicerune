#!/bin/zsh
# Monta o VoiceRune.app no Mac (Fase 5, bloco 4): compila em release, junta binário, ícone e
# Info.plist e assina ad hoc (sem conta de desenvolvedor). O .app fica fora do iCloud, ao lado do
# binário: "$CARGO_TARGET_DIR/release/VoiceRune.app".
#
# Uso: scripts/empacotar-mac.sh            (compila e monta)
#      scripts/empacotar-mac.sh --sem-build (só monta, com o binário que já existe)
set -euo pipefail

raiz=${0:A:h:h}
: "${CARGO_TARGET_DIR:=$HOME/dev/cargo-target/voicerune}"
export CARGO_TARGET_DIR

if [[ "${1:-}" != "--sem-build" ]]; then
    cargo build --release -p voicerune --manifest-path "$raiz/Cargo.toml"
fi

bin="$CARGO_TARGET_DIR/release/voicerune"
app="$CARGO_TARGET_DIR/release/VoiceRune.app"
[[ -x "$bin" ]] || { echo "binário não encontrado: $bin" >&2; exit 1 }

# Versão do workspace (`version = "x.y.z"` do Cargo.toml da raiz).
versao=$(sed -n 's/^version = "\(.*\)"/\1/p' "$raiz/Cargo.toml" | head -1)

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/voicerune"
cp "$raiz/assets/icone/voicerune.icns" "$app/Contents/Resources/voicerune.icns"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>VoiceRune</string>
    <key>CFBundleDisplayName</key>
    <string>VoiceRune</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.alex-filipe.voicerune</string>
    <key>CFBundleExecutable</key>
    <string>voicerune</string>
    <key>CFBundleIconFile</key>
    <string>voicerune</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$versao</string>
    <key>CFBundleVersion</key>
    <string>$versao</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleDevelopmentRegion</key>
    <string>pt-BR</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.utilities</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSMicrophoneUsageDescription</key>
    <string>O VoiceRune ouve o microfone para tirar o ruído da sua voz. O áudio fica só neste Mac.</string>
</dict>
</plist>
EOF

plutil -lint "$app/Contents/Info.plist" >/dev/null
# Ad hoc ("-"): sem identidade. O macOS liga a permissão do mic a esta assinatura.
codesign --force --sign - "$app"
codesign --verify --strict "$app"
echo "pronto: $app"
