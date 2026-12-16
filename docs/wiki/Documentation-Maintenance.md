# Active documentation maintenance

`docs/wiki/*.md` is the reviewed source of the fork wiki. Every protocol, API or
UI change must update the affected page and Development Status in the same
change. Examples and schema must follow the implemented validator. Mark future
features explicitly; never present a roadmap item as working functionality.

GitHub does not create a fork's wiki Git repository until its first page is saved
in the web interface. Initialize Home once at
https://github.com/cormierconsulting/proxmox-backup/wiki, then run:

```powershell
./scripts/Sync-PluginWiki.ps1
```

The script clones the wiki into a temporary directory, copies only maintained
pages, commits only if changed, pushes and removes its temporary checkout after
success. It uses existing Git authentication and never prints tokens. Existing
unrelated wiki pages are retained. Run after every pushed documentation update.
`-WhatIf` checks the source page list without publishing. A missing wiki produces
an actionable failure; it must not be reported as a successful publication.

Future unattended publication needs a separately scoped wiki write credential;
do not assume the Actions GITHUB_TOKEN can push to a wiki. No publishing secret
is created by this foundation change.
