# 5. Hosted LFS: GitHub, Azure DevOps or any Batch API server

**Goal:** LFS objects on a hosted service, managed by AxChemy like any other backend.

| Service | Kind | Notes |
| --- | --- | --- |
| GitHub LFS | `github` | Free quota, then paid per GB of storage and bandwidth |
| Azure DevOps | `azure` | No separate LFS storage charge at the time of writing |
| GitLab, rudolfs, Gitea behind a proxy, etc. | `http` | Any server that speaks the Git LFS Batch API |

Credentials stay in the Git Credential Manager; AxChemy never stores tokens.

## GitHub LFS

```powershell
axp lfs backend add gh --kind github --repo my-org          # one repository per project
axp lfs backend add gh-one --kind github --repo my-org/mygame   # a single repository
axp lfs use mygame gh --dry-run
axp lfs use mygame gh --repo mygame
```

URL pattern: `https://github.com/<owner>/<repo>.git/info/lfs`.

## Azure DevOps

```powershell
axp lfs backend add az --kind azure --repo my-org/MyProject
axp lfs use mygame az --repo mygame
```

URL pattern: `https://dev.azure.com/<org>/<project>/_git/<repo>.git/info/lfs`. The repository
must exist in Azure Repos.

## Any server (Batch API)

Give the full Batch API URL. Use `{repo}` where the repository name goes, so one backend serves
many projects:

```powershell
axp lfs backend add lfs --kind http --url "https://lfs.example.com/{repo}.git/info/lfs"
axp lfs use mygame lfs --repo mygame
```

Without `{repo}` the backend points to a single repository.

## In the app

LFS backends → **+ Add backend** → choose the type. The screen shows the URL that will be written,
a comparison of the kinds (locking, other machines, cost) and a **Test** button.

## Apply and commit

Same as the other backends: dry run, `axp lfs use`, then commit and push `.lfsconfig`. See
[guide 3](03-local-lfs-store.md#2-apply-it-to-the-project) for what happens during the
migration.
