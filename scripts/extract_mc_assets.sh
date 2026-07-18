#!/usr/bin/env bash
# Extrait les textures Minecraft depuis un jar client local vers assets/minecraft/
# Chaque personne qui clone le projet doit lancer ce script (licence Mojang).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/assets/minecraft"
mkdir -p "$OUT"

find_jar() {
  if [[ -n "${MC_JAR:-}" && -f "$MC_JAR" ]]; then
    echo "$MC_JAR"
    return
  fi
  local candidates=(
    "$HOME/.var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher/libraries/com/mojang/minecraft"/*/minecraft-*-client.jar
    "$HOME/.local/share/PrismLauncher/libraries/com/mojang/minecraft"/*/minecraft-*-client.jar
    "$HOME/.minecraft/versions"/*/*.jar
  )
  # shellcheck disable=SC2068
  for j in ${candidates[@]+"${candidates[@]}"}; do
    if [[ -f "$j" && "$j" == *client*.jar ]]; then
      echo "$j"
      return
    fi
  done
  # Fallback: n'importe quel .jar de version officielle
  for j in "$HOME/.minecraft/versions"/*/*.jar; do
    if [[ -f "$j" ]]; then
      echo "$j"
      return
    fi
  done
  return 1
}

JAR="$(find_jar)" || {
  echo "Jar Minecraft introuvable."
  echo "Installe Minecraft / PrismLauncher, ou :"
  echo "  MC_JAR=/chemin/vers/minecraft-*-client.jar $0"
  exit 1
}

echo "Source : $JAR"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

unzip -q -o "$JAR" \
  "assets/minecraft/textures/block/*" \
  "assets/minecraft/textures/gui/container/*" \
  "assets/minecraft/textures/gui/sprites/hud/*" \
  "assets/minecraft/textures/gui/sprites/container/*" \
  "assets/minecraft/textures/colormap/*" \
  -d "$TMP" 2>/dev/null || true

if [[ ! -d "$TMP/assets/minecraft/textures" ]]; then
  echo "Échec : textures absentes du jar."
  exit 1
fi

rsync -a --delete "$TMP/assets/minecraft/" "$OUT/"
echo "OK → $OUT ($(find "$OUT" -type f | wc -l) fichiers)"
echo "Les assets Mojang restent ta responsabilité (pas de redistribution publique)."
