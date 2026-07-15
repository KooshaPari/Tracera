# Wiki: Release process

The release process is: 1) Open a release PR that bumps the version in all Cargo.toml files. 2) The release PR is reviewed by at least one maintainer. 3) After merge, the release is tagged with the version. 4) The release is published to the registry. 5) The release notes are generated from the changelog. 6) The release is announced in Slack.

## See also

- [Glossary](#glossary)
- [Architecture overview](#architecture-overview)
- [Storage backends](#storage-backends)
- [Authentication and authorization](#authentication-and-authorization)
- [Observability](#observability)
- [Deployment topology](#deployment-topology)
- `docs/specs/` — endpoint contracts
- `docs/adrs/` — architectural decisions
- `docs/runbooks/` — operational runbooks
- `docs/tutorials/` — hands-on tutorials
- `../PHENOTYPE_GOVERNANCE.md` — cross-project governance
