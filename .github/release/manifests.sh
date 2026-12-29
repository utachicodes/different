#!/usr/bin/env bash
# manifests.sh <dist> <version> <sequence>: writes <dist>/desktop-stable.json and cli-stable.json, what
# the installed apps, `update` and the install scripts read (crates/release/src/protocol.rs, schema 1):
# each target's file, size and SHA-256. Files are at /release/<app>/files/v<version>/<name> on the site,
# which sends them on to the GitHub release (api/release.mjs). A missing file fails the release.
. "$(dirname "$0")/lib.sh"

dist=$1 v=$2 sequence=$3
app=$(printf '%s' "$NAME" | tr '[:upper:]' '[:lower:]')
repo=${GITHUB_REPOSITORY:?}

desktop() {
  for a in arm64 x64; do
    echo "macos-$a=$NAME-$v-macos-universal.zip"
    echo "macos-$a-dmg=$NAME-$v-macos-universal.dmg"
    echo "linux-$a=$CLI-$v-linux-$a.tar.gz"
    echo "linux-$a-appimage=$CLI-$v-linux-$a.AppImage"
    echo "linux-$a-deb=$CLI-$v-linux-$a.deb"
    echo "linux-$a-rpm=$CLI-$v-linux-$a.rpm"
    echo "windows-$a-setup=$CLI-setup-$v-windows-$a.exe"
    echo "windows-$a-portable=$CLI-$v-windows-$a-portable.exe"
  done
}
cli() {
  for a in arm64 x64; do
    echo "macos-$a=$CLI-$v-darwin-$a.tar.gz"
    echo "linux-$a=$CLI-$v-linux-$a.tar.gz"
    echo "linux-$a-musl=$CLI-$v-linux-$a-musl.tar.gz"
    echo "windows-$a=$CLI-$v-windows-$a.exe"
  done
  echo "sha256sums=SHA256SUMS"
  echo "sha256sums-sig=SHA256SUMS.sig"
  echo "sha256sums-sshsig=SHA256SUMS.sshsig"
  echo "install-sh=install.sh"
  echo "install-ps1=install.ps1"
}

for artifact in desktop cli; do
  targets='{}'
  for pair in $("$artifact"); do
    name=${pair#*=}
    [ -f "$dist/$name" ] || die "Missing $name for $artifact/${pair%%=*}."
    targets=$(jq --arg t "${pair%%=*}" --arg url "/release/$app/files/v$v/$name" --argjson size "$(wc -c < "$dist/$name")" \
      --arg sha "$(sha256 "$dist/$name" | cut -c1-64)" '.[$t] = {url: $url, size: $size, sha256: $sha}' <<< "$targets")
  done
  jq -n --arg app "$app" --arg artifact "$artifact" --arg version "$v" --argjson sequence "$sequence" --argjson targets "$targets" \
    --arg notes "https://github.com/$repo/releases/tag/v$v" --arg at "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    '{schema: 1, app: $app, artifact: $artifact, channel: "stable", sequence: $sequence, published_at: $at,
      release: {version: $version, rollout_percent: 100, notes_url: $notes, distributions: [{kind: "direct"}], targets: $targets}}' \
    > "$dist/$artifact-stable.json"
done
