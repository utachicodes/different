#!/usr/bin/env bash
# Vercel's build (vercel.json): the site with the browser app of the latest release in /app/, or without
# it while there's no release. The address each page names: production's, dev's, or the preview's own.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${VERCEL_ENV:-}" = production ]; then
  SITE_URL=https://different.utachi.website
elif [ "${VERCEL_GIT_COMMIT_REF:-}" = dev ]; then
  SITE_URL=https://dev.different.utachi.website
else
  SITE_URL=https://${VERCEL_URL:-different.utachi.website}
fi
export SITE_URL RELEASE_CHANNEL=stable
app=$(mktemp -d)
if curl -fsSL --retry 3 -o "$app.tar.gz" https://github.com/utachicodes/different/releases/latest/download/web-app.tar.gz; then
  tar -xzf "$app.tar.gz" -C "$app"
  export WEB_APP_DIR=$app
else
  echo "No released browser app yet: the site is built without /app/."
fi
bash site/build.sh

# The text recognition models the browser app fetches (a browser may not follow the site to GitHub for
# them), where it asks for them: /release/different/files/<sha256>/<name>, checked against the manifest.
if [ -n "${WEB_APP_DIR:-}" ]; then
  models=https://github.com/utachicodes/different/releases/download/ocr-models-1.0.0
  while IFS=$'\t' read -r _ name kind sha _; do
    case "$kind/$name" in fp16/* | upstream/*.yml) ;; *) continue ;; esac
    to=site/dist/different/release/different/files/$sha
    mkdir -p "$to"
    curl -fsSL --retry 3 -o "$to/$name" "$models/$name"
    echo "$sha  $to/$name" | sha256sum --check --status || { echo "$name is not the file the manifest names" >&2; exit 1; }
  done < <(grep -v '^#' models/ocr/manifest.tsv)
fi
