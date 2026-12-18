import overview from "../assets/screenshots/overview.png";
import projects from "../assets/screenshots/projects.png";
import project from "../assets/screenshots/project.png";
import newProject from "../assets/screenshots/new.png";
import backends from "../assets/screenshots/backends.png";
import remotes from "../assets/screenshots/remotes.png";
import backups from "../assets/screenshots/backups.png";
import schedules from "../assets/screenshots/schedules.png";
import settings from "../assets/screenshots/settings.png";

/** Screenshots of the app with example data (scripts/screenshots.mjs). */
export const screens = [
  { id: "overview", label: "Overview", img: overview, alt: "Overview: projects, LFS store, Google Drive usage, last backup and recent activity with the equivalent axp commands" },
  { id: "project", label: "Project", img: project, alt: "Project screen: Git remote, LFS backend, backup, the .lfsconfig file and instructions for cloud agents" },
  { id: "new", label: "New project", img: newProject, alt: "New project wizard" },
  { id: "backends", label: "LFS backends", img: backends, alt: "LFS backends: local store, self-hosted and hosted servers, and migration between them" },
  { id: "remotes", label: "Remotes", img: remotes, alt: "rclone remotes such as Google Drive, S3 and SFTP" },
  { id: "backups", label: "Backups", img: backups, alt: "Restic backups in three layers" },
  { id: "schedules", label: "Schedules", img: schedules, alt: "Schedules run by the Windows Task Scheduler" },
  { id: "projects", label: "Projects", img: projects, alt: "Projects list" },
  { id: "settings", label: "Settings", img: settings, alt: "Settings: data folder, secrets, theme and language, tools" },
];
