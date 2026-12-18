#!/usr/bin/env bash
# Plenty Core 0.32.0's screens check runs this once after the app is installed and before the walks
# (PLENTY_SCREENS_BEFORE; the package is $1): the made-up person (tools/screens_seed.sh with the seed the Screens
# workflow built from tools/screens_seed_data.py), so the pictures show a made-up day and not an empty app.
set -euo pipefail
bash "$(dirname "$0")/screens_seed.sh" "${1:?the package}" seed.tar health-app.json
