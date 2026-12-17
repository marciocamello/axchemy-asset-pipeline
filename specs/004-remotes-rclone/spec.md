# Feature Specification: rclone remotes

**Feature Branch**: `004-remotes-rclone` (work directly on `main`, as in the previous ones)

**Created**: 2026-12-15

**Status**: Done (2026-12-15)

**Input**: Approved by the owner on 2026-12-15 ("Sim, começar a 004" — "Yes, start 004"): rclone remotes,
Drive configuration and OAuth, limits, connection test and copy-only mode, without touching the
real `rclone.conf` in the tests.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Register, edit and test remotes (Priority: P1)

The owner registers the transport destinations the backup will use: Google Drive (with their own OAuth
client), Storage Box over SFTP, S3/R2/B2 and a local folder. They edit the fields, test the connection
and see the space used.

**Why this priority**: backups (spec 005) only have somewhere to go after this.

**Independent Test**: with temporary `AXP_HOME` and `rclone.conf`, register a local folder,
test it (OK), see the space; register SFTP and S3 pointing to a closed port and see
"down".

**Acceptance Scenarios**:

1. **Given** no remotes, **When** I register `local-teste` as a local folder, **Then** the remote
   appears in `rclone.conf` (type `alias`), the list shows the type and the root folder, and the test is OK.
2. **Given** an SFTP remote with an unreachable host, **When** I test it, **Then** the result is
   "down" with the cause summarized, within a few seconds.
3. **Given** a remote with a password or secret, **When** I list it (app, CLI or `--json`), **Then** the
   secret never appears: only "set" or "not set".
4. **Given** an existing remote, **When** I edit a field and leave the secret blank, **Then** the
   field changes and the secret stays the same.
5. **Given** a name that is already used or invalid, **When** I register, **Then** nothing is written and the error says
   why.

### User Story 2 - Authorize Google Drive and track the token (Priority: P1)

The Drive OAuth client is in Testing mode: Google invalidates the token every 7 days. The app
opens the browser to authorize, stores the date and warns 2 days before; with the token expired, the
copies to that remote stop with a clear message instead of failing midway.

**Why this priority**: it is the concrete problem that today makes the Drive backup fail without warning.

**Independent Test**: with a fake `rclone` (a script that prints a token), authorize a temporary `drive`
remote; check the token written to the temporary `rclone.conf` and the
authorization date; simulate the date and see "expires in 2 days" and then "expired". No test talks to
Google.

**Acceptance Scenarios**:

1. **Given** a `drive` remote with its own client, **When** I click "Autorizar no navegador" (Authorize in browser),
   **Then** rclone opens the Google page and, when done, the token is written and the
   authorization date recorded.
2. **Given** Testing mode and authorization 5 days ago, **When** I open the app, **Then** the Overview shows
   the warning "token do gdrive expira em 2 dias" (gdrive token expires in 2 days) with a Reautorizar (Reauthorize) button.
3. **Given** an expired token, **When** I ask for a copy to the remote, **Then** the copy does not start and the
   message says to reauthorize.

### User Story 3 - Copy with limits, never sync (Priority: P2)

Every transfer made by the app is `rclone copy`: nothing is deleted at the destination. Each remote has
parallel transfers, a bandwidth limit (including by time of day) and an upload cap over 24 h
(Google accepts ~750 GB/day; the suggested default is 700G).

**Why this priority**: it is the base the spec 005 backup will use; here it is ready and testable
from the CLI.

**Independent Test**: local source folder and local destination remote with an extra file that
does not exist in the source; `axp remote copy`; the extra file is still there; with a 30k cap, the second
copy is refused or cut at the cap.

**Acceptance Scenarios**:

1. **Given** a destination with a file that is not in the source, **When** I copy, **Then** it is still there.
2. **Given** a daily cap and uploads in the last 24 h, **When** I copy, **Then** rclone receives
   `--max-transfer` with what is left; with nothing left, the copy does not even start.
3. **Given** configured limits, **When** I look at the command, **Then** it shows `--transfers`,
   `--bwlimit` and `--max-transfer` matching the screen.

### Edge Cases

- `rclone` not installed: screens and CLI say how to install it; nothing breaks.
- Real `rclone.conf`: the development app and the tests never use it (D-018).
- Remote of a type the app does not edit (OneDrive, WebDAV...): appears in the list, can be tested
  and have limits, but the fields are read-only.
- Remote registered outside the app (command line): appears with default limits and an unknown
  authorization date.
- Root folder does not exist at the destination: the test connects and says "root folder does not exist yet".
- Remote without `about` support (S3): the space shows as "not reported by the service".
- Removing a remote: only takes it out of `rclone.conf` and the app settings; nothing is deleted at the
  destination.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Register remotes of the types Google Drive (`drive`), SFTP (`sftp`), S3-compatible
  (`s3`: AWS, Cloudflare R2, Backblaze B2 and others) and local folder (`alias`), via
  `rclone config create --non-interactive`.
- **FR-002**: Edit fields (`rclone config update`); a blank secret keeps the current one; the SFTP
  password is obscured by rclone (`--obscure`).
- **FR-003**: List remotes from `rclone.conf` with type, non-secret fields, which secrets
  are set and the app settings. Secrets never leave the core.
- **FR-004**: Test the connection by listing the root folder with a short timeout (`--contimeout`,
  `--timeout`, no retries) and classify: `ok`, `ok_empty` (root folder does not exist),
  `auth`, `unreachable`, `error`, with the time in ms. The last test is recorded.
- **FR-005**: Show space (`rclone about --json`) when the service reports it.
- **FR-006**: Authorize `drive` remotes through the browser (`rclone authorize`), write the token and the
  date. In Testing mode, compute expiry in 7 days; warn starting 2 days before.
- **FR-007**: Limits per remote: transfers (1–32), bandwidth limit (`--bwlimit`
  format, including by time of day), upload cap over 24 h (`700G`, `off`).
- **FR-008**: Copy only with `rclone copy` (never `sync`, `move` or file deletion), with the
  remote's limits; counts the bytes sent in the last 24 h and respects the cap.
- **FR-009**: Remove a remote from `rclone.conf` (nothing is deleted at the destination).
- **FR-010**: Real Remotes screen (list, registration, editing, test, authorization, limits, status) and
  real warnings in the Overview (token expiring or expired).
- **FR-011**: CLI with parity: `axp remote list|show|add|set|remove|test|status|authorize|copy`,
  all with `--json`; the app shows the equivalent command.
- **FR-012**: Every action goes into the history with the equivalent `axp` command (no secrets).

### Key Entities

- **Remote** (in `rclone.conf`): name, rclone type, options.
- **RemoteSettings** (in `config.json` v3): name, root folder, transfers, bandwidth, 24 h cap,
  OAuth Testing mode, authorization date, last test.
- **RemoteView**: Remote without secrets + settings + token state.
- **TestResult**: status, message, ms.
- **Usage**: total, used, free (optional).
- **CopyResult**: files and bytes sent, whether it stopped at the cap, command.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Testing an unreachable remote answers in less than 15 s.
- **SC-002**: No secret appears in the output of the CLI, the app or the history (automated test).
- **SC-003**: No test uses the real `rclone.conf` or talks to Google.
- **SC-004**: After a copy, no file at the destination that was not in the source disappears.

## Assumptions

- rclone 1.76 or newer installed (for example with winget). The app does not install rclone.
- `rclone.conf` without an encryption password; with a password, the app warns and cannot edit it
  (out of scope).
- Continuous status through `rclone rcd` is left for the scheduler (spec 006); here the status is on demand.
- Restic backups use these remotes in spec 005.
