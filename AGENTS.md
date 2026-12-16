# Plugin framework development

- Framework development lives on `codex/plugin-protocol`; official upstream is
  `https://git.proxmox.com/git/proxmox-backup.git`. The GitHub upstream mirror
  can lag. Check official source before planning compatibility changes.
- Keep `docs/wiki` active: update protocol, API and Development Status pages in
  the same change as implementation, then publish with `scripts/Sync-PluginWiki.ps1`
  after pushing. Report publication failures accurately.
- Keep manifest schema, Rust validation, example manifests and capability mapping
  consistent. Protocol 1.0 supports signed declarative packages. Legacy remote-agent
  protocol 0.1 remains experimental until its enrollment and conformance gates pass.
- Do not label descriptor registration as agent installation or activation.
  Keep execution unavailable until identity, authorization and trust checks exist.
- Do not load arbitrary plugin code into PBS. Preserve local encryption key
  custody and existing PBS backup datastore authorization.
- Portable protocol tests run from an isolated copy outside `.cargo/config.toml`,
  which selects Debian packaged crates. Full PBS integration needs a Debian build
  and a disposable PBS test server; record the distinction in validation notes.
- Build deployable artifacts on Debian 13 with `scripts/build-plugin-release.sh`.
  Keep signing keys outside the checkout and release. Record the source commit,
  package checksums and installed-service lifecycle report with each candidate.
