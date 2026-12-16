#!/usr/bin/env bash
# The Screens check's set-up on the emulator, before the app's first start: a made-up person's things (made-up data
# only, from tools/screens_seed_data.py, written the way the app keeps them by its screens_seed example), and their
# answer to "Allow screenshots in this app?" already Allow, so the pictures show the app (until it's answered, the
# app hides itself from screenshots and the pictures are black). The look is True black, a new install's. Written
# only into the debug build's own folder on the test emulator (run-as); a release build, and any real install, still
# starts hidden. Everything is read back afterwards and the check fails if anything differs.
#   screens_seed.sh <package> <seed.tar> <the app's state file, e.g. news-app.json>
set -euo pipefail
pkg="${1:?the package of the app}"
tar="${2:?the made-up person folder, as a tar}"
state="${3:?the state file of the app}"
dir=files/rust
here="$(mktemp -d)"
tar -xf "$tar" -C "$here"
# handed over as base64 inside the command, in pieces (adb exec-in's stdin never reached run-as on the emulator)
adb shell "run-as $pkg sh -c 'rm -rf $dir files/seed.b64 && mkdir -p $dir'" < /dev/null
base64 -w0 "$tar" | fold -w 3000 | while read -r part; do
  adb shell "echo $part | run-as $pkg sh -c 'cat >> files/seed.b64'" < /dev/null
done
adb shell "run-as $pkg sh -c 'base64 -d files/seed.b64 > files/seed.tar && tar -xf files/seed.tar -C $dir && rm files/seed.b64 files/seed.tar'" < /dev/null
# read back: every file the same, byte for byte
bad=0
while IFS= read -r f; do
  want="$(sha256sum "$here/$f" | cut -d' ' -f1)"
  got="$(adb exec-out run-as "$pkg" sha256sum "$dir/$f" < /dev/null | cut -d" " -f1)"
  if [ "$want" != "$got" ]; then
    echo "not seeded: $dir/$f reads $got, not $want"
    bad=1
  fi
done < <(cd "$here" && find . -type f | sed 's#^\./##')
# and the state file says what the check needs
back="$(adb exec-out run-as "$pkg" cat "$dir/$state")"
if ! printf '%s' "$back" | python3 -c '
import json, sys
s = json.load(sys.stdin).get("shared", {})
sys.exit(0 if s.get("plenty_screenshots_asked") is True and s.get("plenty_secure_screen") is False
         and s.get("plenty_theme_mode") == 3 else 1)'; then
  echo "screenshots not allowed: $dir/$state reads '$back'"
  bad=1
fi
[ "$bad" = 0 ] || exit 1
echo "made-up person seeded and screenshots allowed ($dir: $(cd "$here" && find . -type f | wc -l) files)"
