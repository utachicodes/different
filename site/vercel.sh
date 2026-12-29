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
