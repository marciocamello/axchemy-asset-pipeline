# 12. Cloud AI agents and LFS

**Goal:** coding agents that run in the cloud (Claude Code on the web, Codex, Copilot agents,
CI jobs) work on your code without trying to download, edit or break your binaries.

With a local store or a private LFS server, cloud agents cannot reach the LFS objects. That is
fine: they only need the code. They just have to know it.

## Generate the instructions

**App:** project screen → **Cloud agents** → copy.

**CLI:**

```powershell
axp project agents mygame
```

Paste the text into the project's `AGENTS.md` (or `CLAUDE.md`). It tells agents to:

- clone with `GIT_LFS_SKIP_SMUDGE=1` (or `git lfs install --skip-smudge`), so only the code and
  the LFS pointer files are downloaded;
- treat `.uasset`, `.umap`, textures, audio and `.blend` files as pointer text files and never
  open, edit or delete them;
- never run `git lfs pull`, `fetch`, `push` or `migrate`;
- not change `.lfsconfig`, `.gitattributes` or `.gitignore` without asking;
- work in `Source/`, `Config/`, scripts and docs.

The app copies the text to the clipboard; it never writes into your project.

## In CI

The same rule applies to CI jobs that only build code or run linters:

```yaml
env:
  GIT_LFS_SKIP_SMUDGE: "1"
```
