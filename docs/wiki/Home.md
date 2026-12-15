# PBS standardized integrations

Development branch: [codex/plugin-protocol](https://github.com/cormierconsulting/proxmox-backup/tree/codex/plugin-protocol).
First integration: [pbsgui codex/pbs-plugin-integration](https://github.com/cormierconsulting/pbsgui/tree/codex/pbs-plugin-integration).

This fork begins a standardized integration system managed directly from the PBS
web interface. Protocol **0.1 is a draft**, with no stable compatibility promise
before 1.0. It adds a remote-agent control plane without changing PBS backup
storage or the data transfer protocol. This is an independent fork, not an
official Proxmox extension mechanism.

- [Protocol and security](Plugin-Protocol)
- [PBS UI and API](Plugin-Management)
- [First integration analysis](PBSGui-Requirements)
- [Roadmap and validation](Development-Status)
- [Documentation maintenance](Documentation-Maintenance)

The initial implementation installs declarative integration descriptors only.
It does not install agent binaries, execute plugin code, dispatch operations or
enable remote access. Entries remain `registered` until secure enrollment and
the execution transport are implemented. Do not use it as a production plugin
runtime yet.
