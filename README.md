# redo

Durability for every tenant's Stratum, and its backup at a second site. Not per tenant.

Each tenant's Stratum holds no durable state; a write is acked once the redo instance local to the cluster
has it on disk (a regional, two-zone volume), and that instance ships it asynchronously to the redo service
at another site, tagged by trust domain and tenant id. A tenant's Stratum starting anywhere replays its tenant
from here (a compacted snapshot per tenant plus the tail behind it). Restore is to the latest state.

Decision record: `stratum-per-tenant-2026-10-25` (schematic roadmap), items 5–8 and 11, and its
"Scope now" section and 2026-10-28 addendum (the second site is redo to redo); `tenant-deletion-2026-10-27`.
Work arrives as issues; see github.com/tacplus-dev/looper.

## The service

A tacplus service in Rust, a `/system` service (`spiffe://<td>/system/services/redo`): the custodian of every
tenant's log, in no tenant (#19; decisions/s2s-never-crosses-tenants-2026-10-31.md, its 2026-11-07 addendum). It serves:

- **`redolog.Redo`**, the sys contract (tacplus `sys/redo.proto`), to every tenant's Stratum: `Append` (acked
  `DURABILITY_LOCAL` once on this site's disk, `DURABILITY_REMOTE` once the second site has it too) and `Replay`
  (the snapshot, then the tail). The tenant a write belongs to is the verified `tid` claim of a caller in a
  tenant (`/tenants/<name>`), never a request field: `redolog`'s `tenant` fields are deprecated and ignored (tacplus#258).
- **`redo.RedoSite`** ([proto/services/redo.proto](proto/services/redo.proto)), to the `/system` redo of another deployment:
  `Append`, the stream one site ships its tenants' logs over, and their deletions.

How it works is in [proto/services/redo.proto](proto/services/redo.proto) and [src/service.rs](src/service.rs);
the logs on disk in [src/store.rs](src/store.rs), shipping in [src/ship.rs](src/ship.rs).

The second site is behind one interface ([src/site.rs](src/site.rs)). The tests reach a second in-process site
through it. The deployed link between two deployments is a generated cross-deployment S2S client
([tacplus#204](https://github.com/tacplus-dev/tacplus/issues/204)); until it lands, no second site is
configured, and a write owed `DURABILITY_REMOTE` is refused.

## Building

The gates, `just gates` ([justfile](justfile)): generate with tacplus as `tacplus.lock` pins it (`tacplus build`, run in the lock's `build_image`; the
lock pins a release of the floor `tacplus.yaml` declares, tacplus 2.8 (2.8.0, `build:2.8.0` by digest), and moves only with
`tacplus pin`, in a commit), then
`cargo build --all-targets --locked` and `cargo test --locked` (with `protoc` on the path: a dependency's build script runs it).
`tacplus build` resolves `depends` (kernel, for its tenant tombstones) through the private tacplus-dev/registry,
so it needs GitHub credentials that can read it. They run in the build pipeline (gitlab.com/tacplus-dev/build, see
tacplus-dev/looper's README): on every land, in the lock's `build_image`, followed by the security checks on the
tree the gates generated. Those checks' cargo-deny reads [deny.toml](deny.toml): looper-scan's default policy, plus
the generated crates clarified as Apache-2.0, the license of the header `tacplus.yaml` puts on every generated
file, because tacplus 2.6.1 writes no `license` into their manifests
([tacplus#368](https://github.com/tacplus-dev/tacplus/issues/368)). There is no GitHub workflow for the gates
([PROPOSALS.md](PROPOSALS.md)).

## The image

The [Dockerfile](Dockerfile) compiles nothing: it layers its platform's pre-built `bin/redo-linux-${TARGETARCH}`
(static musl, which `just gates` cross-builds for both platforms with cargo-zigbuild: `just release-binaries`) and
the launcher release `LAUNCHER_VERSION` (v0.1.0, each platform's asset verified by its sha256), onto `BASE_IMAGE`
(`debian:trixie-slim` by default), with the build args `VERSION`, `VCS_REF` and `TARGETARCH`, for linux/arm64 and
linux/amd64 in one buildx build. A launcher a pipeline puts beside the Dockerfile is not taken: the fleet's is built
from the commit it pins, whose probe before v0.1.0 spoke TLS to the plaintext port and killed redo (#23). It runs
as 65532:65532, owning `/var/lib/redo` (`Config.data_dir`'s default), under the launcher, which probes the chassis's
plaintext health port, 8444, with no `HEALTH_CA`. `cargo test` checks it against those inputs (tests/release.rs, #15).
