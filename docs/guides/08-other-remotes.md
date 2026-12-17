# 8. Other remotes: S3, R2, B2, SFTP/NAS or a disk

**Goal:** a backup destination other than Google Drive. Everything in guides 9–11 works the same
with any remote.

Secrets always go through `--secret-stdin <field>` (read from standard input, never shown in
output, screens or history). `--root` is the folder inside the remote where AxChemy writes.

## S3-compatible: AWS S3, Cloudflare R2, Backblaze B2, MinIO, Wasabi

```powershell
# Cloudflare R2
axp remote add r2 --kind s3 --set provider=Cloudflare --set access_key_id=XXXX `
  --secret-stdin secret_access_key --set endpoint=https://ACCOUNT.r2.cloudflarestorage.com `
  --root axchemy-backups

# AWS S3
axp remote add s3 --kind s3 --set provider=AWS --set region=eu-west-1 `
  --set access_key_id=XXXX --secret-stdin secret_access_key --root my-bucket/axchemy
```

Any field rclone accepts for its `s3` backend can be passed with `--set`
(see <https://rclone.org/s3/>). Backblaze B2 and MinIO work through their S3 endpoints.

## SFTP: a NAS, a VPS or a storage box

```powershell
axp remote add nas --kind sftp --set host=nas.example.com --set port=22 `
  --set user=backup --secret-stdin pass --root AxChemyBackups
```

rclone stores the SFTP password obscured in `rclone.conf`. Key-based login works too:
`--set key_file=X:\keys\id_ed25519`.

## A local or external disk

```powershell
axp remote add usb --kind local --set remote=X:\Backups
```

Handy for a second copy on a USB disk you unplug afterwards.

## In the app

Remotes → **+ New remote** → choose the type. Each form has a **How to set up** panel and the
fields rclone needs. **Test** lists the root folder.

## Common commands

```powershell
axp remote list
axp remote show nas           # without secrets
axp remote test nas
axp remote set nas --transfers 8 --bwlimit off
axp remote remove nas         # only removes it from rclone.conf; nothing is deleted there
```

Next: [9. Restic backups](09-restic-backups.md).
