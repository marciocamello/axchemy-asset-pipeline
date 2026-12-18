// Takes the screenshots used on the site from the desktop app running in a browser with its
// example data (no core, no real paths). Start the app's frontend first:
//
//   cd apps/desktop && pnpm dev            # http://localhost:1420
//   cd site && pnpm screenshots            # or: APP_URL=http://localhost:5199 pnpm screenshots
//
// Needs Playwright with Chromium (`pnpm dlx playwright install chromium` once).
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";

const appUrl = process.env.APP_URL ?? "http://localhost:1420";
const outDir = fileURLToPath(new URL("../src/assets/screenshots/", import.meta.url));
const screens = {
  overview: "/",
  projects: "/projetos",
  project: "/projetos/meujogo",
  new: "/novo",
  backends: "/backends",
  remotes: "/remotes",
  backups: "/backups",
  schedules: "/agendamentos",
  settings: "/configuracoes",
};

const browser = await chromium.launch();
const ctx = await browser.newContext({
  viewport: { width: 1440, height: 900 },
  deviceScaleFactor: 2,
  colorScheme: "dark",
});
await ctx.addInitScript(() => {
  localStorage.setItem("axp.language", "en");
  localStorage.setItem("axp.theme", "dark");
});
const page = await ctx.newPage();
for (const [name, route] of Object.entries(screens)) {
  await page.goto(`${appUrl}/#${route}`, { waitUntil: "networkidle" });
  await page.waitForTimeout(1000);
  await page.screenshot({ path: `${outDir}${name}.png` });
  console.log(`screenshot ${name}.png`);
}
await browser.close();
