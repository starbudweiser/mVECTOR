#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
# Édition de développement isolée (.dev)
rm -rf "$HOME/Library/Application Support/fr.stephan.mvector.dev"
APP_NAME="mVECTOR Dev" \
BUNDLE_ID="fr.stephan.mvector.dev" \
OUT_DIR="$ROOT/dist" \
  "$ROOT/build.sh"
echo "Édition dev prête : $ROOT/dist/mVECTOR Dev.app"
