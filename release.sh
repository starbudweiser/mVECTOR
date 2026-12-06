#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
NOTARIZE="/Volumes/OWC 6To/TAF/DEV/_TOOLS/notarize_app.sh"

"$ROOT/build.sh"
if [ -x "$NOTARIZE" ]; then
  "$NOTARIZE" "$ROOT/dist/mVECTOR.app"
fi
