#!/usr/bin/env bash
# Stage the SnipeDeck Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.snipedeck-nightly"
mv "$stage/bin/snipedeck" "$stage/bin/.snipedeck-nightly/snipedeck-bin"
cp "$here/nightly-package-launch.sh" "$stage/bin/snipedeck"
chmod 755 "$stage/bin/snipedeck"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
