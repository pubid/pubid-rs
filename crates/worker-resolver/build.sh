#!/bin/sh
# The wrangler build command (wrangler.jsonc): stamp the worker with the
# commit it is built from, so /health's `build_sha` names the deployed
# build. A tree with uncommitted changes is marked `-dirty`.
set -eu
sha="$(git rev-parse HEAD)"
if [ -n "$(git status --porcelain)" ]; then
  sha="$sha-dirty"
fi
PUBID_BUILD_SHA="$sha" exec worker-build --release
