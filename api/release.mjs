// /release/different/…: what the installed apps, the install scripts and the site's download buttons ask
// for, answered from the repository's GitHub releases (vercel.json sends the path here).
//   <artifact>/stable.json      the latest release's manifest (.github/release/manifests.sh)
//   <artifact>/stable/<target>  that target's file; the install scripts as text
//   files/<key>/<name>          a release's file: v<version> as the key, or the version in its name; or a
//                               text recognition model (MODELS), which the browser app gets from the site
//                               itself (site/vercel.sh)
// Nothing is trusted here: the apps check every file against checksums signed with the release key.
import { createHash } from "node:crypto";

const RELEASES = "https://github.com/utachicodes/different/releases";
const NAME = /^[A-Za-z0-9][A-Za-z0-9._-]*$/;

const text = (status, body) => new Response(body, { status, headers: { "content-type": "text/plain; charset=utf-8" } });
// Kept a minute, then served as it was while it's asked for again, and for a day if GitHub doesn't answer.
const CACHE = "public, max-age=0, s-maxage=60, stale-while-revalidate=86400, stale-if-error=86400";
const to = (url) => new Response(null, { status: 302, headers: { location: url, "cache-control": CACHE } });

// The last manifests read, for when GitHub doesn't answer.
const last = new Map();

// (GitHub drops a request now and then: asked three times, a few seconds each.)
async function manifest(artifact) {
  for (let left = 2; ; left--) {
    try {
      const r = await fetch(`${RELEASES}/latest/download/${artifact}-stable.json`, { redirect: "follow", signal: AbortSignal.timeout(3000) });
      if (r.status === 404) return null;
      if (!r.ok) throw new Error(`GitHub answered ${r.status}`);
      const body = await r.text();
      last.set(artifact, body);
      return body;
    } catch (e) {
      if (left > 0) continue;
      if (last.has(artifact)) return last.get(artifact);
      throw e;
    }
  }
}

// The release holding models/ocr/manifest.tsv's files, each named by the SHA-256 the apps ask for it by.
const MODELS = "ocr-models-1.0.0";
const MODEL = /^(arabic_)?PP-[A-Za-z0-9_.-]+\.(onnx|yml)$/;

function file(key, name) {
  if (MODEL.test(name)) return `${RELEASES}/download/${MODELS}/${name}`;
  const version = /^v(\d+\.\d+\.\d+)$/.exec(key)?.[1] ?? /-(\d+\.\d+\.\d+)-/.exec(name)?.[1];
  return version ? `${RELEASES}/download/v${version}/${name}` : `${RELEASES}/latest/download/${name}`;
}

export async function GET(request) {
  const path = (new URL(request.url).searchParams.get("path") ?? "").split("/").filter(Boolean);
  if (path.some((p) => !NAME.test(p))) return text(400, "Not a release path.\n");
  const [artifact, channel, target] = path;
  if (artifact === "files" && path.length === 3) return to(file(channel, target));
  if (artifact !== "desktop" && artifact !== "cli") return text(404, "Not found.\n");
  if (channel !== "stable" && channel !== "stable.json") return text(404, "There is no such channel.\n");
  let body;
  try {
    body = await manifest(artifact);
  } catch {
    return text(502, "The release could not be read. Try again in a moment.\n");
  }
  if (body === null) return text(404, "There is no release yet.\n");
  if (channel === "stable.json" && path.length === 2) {
    const etag = `"${createHash("sha256").update(body).digest("hex").slice(0, 32)}"`;
    const headers = { etag, "content-type": "application/json", "cache-control": CACHE };
    return request.headers.get("if-none-match")?.includes(etag) ? new Response(null, { status: 304, headers }) : new Response(body, { headers });
  }
  const url = path.length === 3 && JSON.parse(body).release.targets[target]?.url;
  if (!url) return text(404, "The release has no such file.\n");
  const [key, name] = url.split("/").slice(-2);
  if (!target.startsWith("install-")) return to(file(key, name));
  // As text: PowerShell's irm hands a download of another kind on as bytes, which iex can't run.
  const script = await fetch(file(key, name), { redirect: "follow" });
  return script.ok ? text(200, await script.text()) : text(502, "The install script could not be read.\n");
}
