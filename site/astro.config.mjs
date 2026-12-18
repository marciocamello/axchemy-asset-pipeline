// @ts-check
import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";

const repo = "https://github.com/marciocamello/axchemy-asset-pipeline";

export default defineConfig({
  site: "https://marciocamello.github.io",
  base: "/axchemy-asset-pipeline",
  trailingSlash: "always",
  integrations: [
    starlight({
      title: "AxChemy Asset Pipeline",
      description:
        "Desktop app and CLI for game projects that keep code in Git and big binary assets in Git LFS.",
      logo: { src: "./src/assets/logo.svg", alt: "AxChemy" },
      favicon: "/favicon.svg",
      social: [
        { icon: "github", label: "GitHub", href: repo },
      ],
      customCss: ["./src/styles/theme.css"],
      lastUpdated: false,
      pagination: true,
      sidebar: [
        {
          label: "Start here",
          items: [
            { label: "All guides", link: "/guides/" },
            { label: "Recipe: Git + Google Drive + Restic", link: "/guides/recipe-git-gdrive-restic/" },
            { label: "1. Getting started", link: "/guides/01-getting-started/" },
            { label: "2. Register a project", link: "/guides/02-register-a-project/" },
          ],
        },
        {
          label: "LFS backends",
          items: [
            { label: "3. Local LFS store", link: "/guides/03-local-lfs-store/" },
            { label: "4. Self-hosted LFS server", link: "/guides/04-self-hosted-lfs-server/" },
            { label: "5. Hosted LFS", link: "/guides/05-hosted-lfs/" },
            { label: "6. Move between backends", link: "/guides/06-migrate-between-backends/" },
          ],
        },
        {
          label: "Backups",
          items: [
            { label: "7. Google Drive remote", link: "/guides/07-google-drive-remote/" },
            { label: "8. Other remotes", link: "/guides/08-other-remotes/" },
            { label: "9. Restic in three layers", link: "/guides/09-restic-backups/" },
            { label: "10. Schedules", link: "/guides/10-schedules/" },
            { label: "11. Verify and restore", link: "/guides/11-verify-and-restore/" },
          ],
        },
        {
          label: "Day to day",
          items: [
            { label: "12. Cloud AI agents and LFS", link: "/guides/12-cloud-agents/" },
            { label: "13. New PC or reinstall", link: "/guides/13-move-to-a-new-pc/" },
            { label: "14. Logs and troubleshooting", link: "/guides/14-logs-and-troubleshooting/" },
          ],
        },
        {
          label: "Reference",
          items: [
            { label: "axp CLI reference", link: "/reference/cli/" },
            { label: "Screenshots", link: "/screenshots/" },
          ],
        },
        {
          label: "Project",
          items: [
            { label: "Roadmap", link: "/project/roadmap/" },
            { label: "Changelog", link: "/project/changelog/" },
            { label: "Decision log", link: "/project/decisions/" },
            { label: "Contributing", link: "/project/contributing/" },
          ],
        },
      ],
    }),
  ],
});
