// Confere as traduções (spec 010): toda chave de t("...") no código tem inglês, e avisa de
// Uso: npm run i18n:check [-- caminho ...]  (só os arquivos cujo caminho começa assim)
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../src", import.meta.url));
const { en } = await import(new URL("../src/i18n/en/index.ts", import.meta.url));

function* files(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) {
      if (name === "i18n" || name === "ui") continue;
      yield* files(p);
    } else if (/\.(ts|tsx)$/.test(name)) yield p;
  }
}

const only = process.argv.slice(2).map((a) => a.replace(/\\/g, "/").replace(/^(\.\/)?(src\/)?/, ""));
const KEY = /\bt\(\s*"((?:[^"\\]|\\.)*)"/g;
const missing = new Map();
let keys = 0;
for (const f of files(root)) {
  const rel = relative(root, f).replace(/\\/g, "/");
  if (only.length && !only.some((o) => rel.startsWith(o))) continue;
  const src = readFileSync(f, "utf8");
  for (const m of src.matchAll(KEY)) {
    keys++;
    const k = JSON.parse(`"${m[1]}"`);
    if (!(k in en)) {
      const line = src.slice(0, m.index).split("\n").length;
      if (!missing.has(k)) missing.set(k, `${relative(root, f)}:${line}`);
    }
  }
}
// A mesma chave em dois dicionários com traduções diferentes: o último ganha sem avisar.
const dir = new URL("../src/i18n/en/", import.meta.url);
const seen = new Map();
let clashes = 0;
for (const name of readdirSync(dir)) {
  if (name === "index.ts") continue;
  const mod = await import(new URL(name, dir));
  for (const dict of Object.values(mod)) {
    for (const [k, v] of Object.entries(dict)) {
      const prev = seen.get(k);
      if (prev && prev.v !== v) {
        clashes++;
        console.log(`tradução diferente: ${JSON.stringify(k)} → ${prev.file}: ${JSON.stringify(prev.v)} · ${name}: ${JSON.stringify(v)}`);
      }
      if (!prev) seen.set(k, { v, file: name });
    }
  }
}
for (const [k, where] of missing) console.log(`sem inglês: ${where}  ${JSON.stringify(k)}`);
console.log(`${keys} chamadas de t(), ${Object.keys(en).length} traduções, ${missing.size} sem inglês`);
process.exit(missing.size || clashes ? 1 : 0);
