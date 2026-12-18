# Website

The project website, published on GitHub Pages at
<https://marciocamello.github.io/axchemy-asset-pipeline/>. Built with
[Astro](https://astro.build) and [Starlight](https://starlight.astro.build).

- `src/pages/index.astro`: the home page.
- `src/pages/screenshots.astro`: every screen of the app.
- Guides, CLI reference, roadmap, changelog, decisions and contributing are **not** written
  here: `scripts/sync-docs.mjs` copies them from `docs/` (and `CONTRIBUTING.md`) into
  `src/content/docs/` on every `dev` and `build`. Edit the originals; the copies are not
  committed.
- `src/assets/screenshots/`: taken from the desktop app with its example data by
  `scripts/screenshots.mjs`.

```powershell
cd site
pnpm install
pnpm dev          # http://localhost:4321/axchemy-asset-pipeline/
pnpm build        # static site in site/dist
```

New guide in `docs/guides/`? Add it to the sidebar in `astro.config.mjs` and to the map at the
top of `scripts/sync-docs.mjs` if its name does not start with a number.

Publishing is done by `.github/workflows/pages.yml` on every push to `main` that touches
`site/` or `docs/`. In the repository settings, **Pages → Source** must be **GitHub Actions**.

To refresh the screenshots:

```powershell
cd apps/desktop; pnpm dev          # the app in the browser, with example data
cd site; pnpm screenshots          # needs: pnpm exec playwright install chromium (once)
```
