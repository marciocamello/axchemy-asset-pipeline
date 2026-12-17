# Security policy

AxChemy Asset Pipeline handles credentials (Restic passwords, rclone tokens, Git credentials
through Git's own credential manager), so security reports matter to us.

## Reporting a vulnerability

**Please do not open a public issue.** Use GitHub's private reporting instead:
[Report a vulnerability](https://github.com/marciocamello/axchemy-asset-pipeline/security/advisories/new)
(repository **Security** tab → **Report a vulnerability**).

Include what you found, how to reproduce it and the impact you expect. You should get an answer
within a few days. Once a fix is released, we are happy to credit you if you want.

## Supported versions

The project is pre-1.0; only the latest commit on `main` (and, later, the latest release)
receives security fixes.

## What counts

- Secrets (passwords, tokens, keys) leaking into logs, command output, the history database,
  exported `.axpbackup` files without the user asking, or the screen.
- Ways to make the app delete or overwrite data on a backend, store, remote or project folder.
- Weaknesses in the encryption of exported passwords (`secrets.bin`, see `docs/DECISIONS.md`,
  D-045).
- Command or argument injection when calling git, git-lfs, rclone, restic or `schtasks`.
