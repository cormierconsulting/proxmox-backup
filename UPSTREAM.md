# Official source provenance

The initial development baseline is the **exact source tree** of official
Proxmox Backup Server commit `c400b4940e640c59815eb120f2eeaee7e97515b6`
(workspace version 4.2.15) from
`https://git.proxmox.com/git/proxmox-backup.git`, retrieved 2026-12-15.

GitHub's read-only mirror master was still 3.2.4. A direct fast-forward to the
official history was rejected by GitHub because an intermediate commit contains
`tests/pxar/backup-client-pxar-expected.ppxar` above its 100 MiB limit. That file
is absent from the current official source tree. No current source files were
removed or replaced to publish the baseline.

The fork therefore imports the official source tree in a single attributed
snapshot commit, parented on the GitHub mirror master. Framework changes follow
that baseline in a separate commit. The baseline commit tree can be compared
directly with the official commit tree; history intentionally differs.

For future upstream updates, compare against this official commit and import a
reviewed source snapshot or selected patches. Merging the entire missing history
will reintroduce the GitHub file-size rejection. Keep official commit provenance
and source differences documented here. This does not claim upstream endorsement.

On Windows, the Linux-only filename `etc/run-proxmox\\x2dbackup.mount` requires
an `etc/` sparse-checkout exclusion and per-command `core.protectNTFS=false`
when populating the index. The committed source tree retains this file. Perform
full PBS builds on Debian, where the original filenames and packaged dependency
layout work normally.
