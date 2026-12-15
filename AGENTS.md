# Plugin framework development

- Framework development lives on `codex/plugin-protocol`; official upstream is
  `https://git.proxmox.com/git/proxmox-backup.git`. The GitHub upstream mirror
  can lag. Check official source before planning compatibility changes.
- Keep `docs/wiki` active: update protocol, API and Development Status pages in
  the same change as implementation, then publish with `scripts/Sync-PluginWiki.ps1`
  after pushing. Report publication failures accurately.
- Keep manifest schema, Rust validation, PBSGui manifest and capability mapping
  consistent. Protocol 0.1 remains draft until enrollment and conformance gates pass.
- Do not label descriptor registration as agent installation or activation.
  Keep execution unavailable until identity, authorization and trust checks exist.
- Do not load arbitrary plugin code into PBS. Preserve local encryption key
  custody and existing PBS backup datastore authorization.
- Portable protocol tests run from an isolated copy outside `.cargo/config.toml`,
  which selects Debian packaged crates. Full PBS integration needs a Debian build
  and a disposable PBS test server; record the distinction in validation notes.
