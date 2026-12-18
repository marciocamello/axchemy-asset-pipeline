// Copies the Markdown in ../docs (and a few root files) into src/content/docs so Starlight can
// render it. The files in the repository stay the single source of truth: the copies are
// generated on every `dev`/`build` and are not committed.
//
// For each file: the first "# Heading" becomes the `title` front matter, relative links to
// other synced files become site links, and links to anything else point at GitHub.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "..", "..");
const out = resolve(here, "..", "src", "content", "docs");
const BASE = "/axchemy-asset-pipeline";
const GITHUB = "https://github.com/marciocamello/axchemy-asset-pipeline";

// repository path -> site slug
const pages = new Map([
  ["docs/guides/README.md", "guides"],
  ["docs/guides/recipe-git-gdrive-restic.md", "guides/recipe-git-gdrive-restic"],
  ["docs/cli-reference.md", "reference/cli"],
  ["docs/ROADMAP.md", "project/roadmap"],
  ["docs/CHANGELOG.md", "project/changelog"],
  ["docs/DECISIONS.md", "project/decisions"],
  ["CONTRIBUTING.md", "project/contributing"],
]);
for (let i = 1; i <= 99; i++) {
  // numbered guides: 01-getting-started.md ... found by prefix
  const prefix = String(i).padStart(2, "0") + "-";
  const dir = join(repo, "docs", "guides");
  for (const f of readdirSafe(dir)) {
    if (f.startsWith(prefix) && f.endsWith(".md")) pages.set(`docs/guides/${f}`, `guides/${f.slice(0, -3)}`);
  }
}

function readdirSafe(dir) {
  try {
    return readdirSync(dir);
  } catch {
    return [];
  }
}

function rewriteLink(fromRepoPath, target) {
  if (/^[a-z]+:|^#|^\//i.test(target)) return target;
  const [path, hash = ""] = target.split("#");
  const resolved = posix.normalize(posix.join(posix.dirname(fromRepoPath), path));
  const anchor = hash ? `#${hash}` : "";
  const slug = pages.get(resolved);
  if (slug) return `${BASE}/${slug}/${anchor}`;
  const kind = existsSync(join(repo, resolved)) && !resolved.includes(".") ? "tree" : "blob";
  return `${GITHUB}/${kind}/main/${resolved}${anchor}`;
}

let count = 0;
for (const [src, slug] of pages) {
  const text = readFileSync(join(repo, src), "utf8").replace(/\r\n/g, "\n");
  const lines = text.split("\n");
  const h1 = lines.findIndex((l) => /^# /.test(l));
  const title = h1 >= 0 ? lines[h1].slice(2).replace(/`/g, "").trim() : slug;
  if (h1 >= 0) lines.splice(h1, 1);
  let body = lines.join("\n").trimStart();
  // [text](link) outside code blocks
  let inFence = false;
  body = body
    .split("\n")
    .map((l) => {
      if (/^\s*```/.test(l)) inFence = !inFence;
      if (inFence) return l;
      return l.replace(/\]\(([^)\s]+)\)/g, (_, t) => `](${rewriteLink(src, t)})`);
    })
    .join("\n");
  const fm = [
    "---",
    `title: ${JSON.stringify(title)}`,
    `editUrl: ${JSON.stringify(`${GITHUB}/edit/main/${src}`)}`,
    "---",
    "",
    `<!-- Generated from ${src} by site/scripts/sync-docs.mjs. Edit the original file. -->`,
    "",
  ].join("\n");
  const file = join(out, `${slug === "guides" ? "guides/index" : slug}.md`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, fm + body);
  count++;
}
console.log(`sync-docs: ${count} pages from docs/ into src/content/docs`);
