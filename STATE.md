# State: redo

Overwritten to stay current (loopers and agents). Last updated: 2026-12-08 by the project looper (the release binaries per platform).

- **Version / line:** v0.2.3 (source tags on main; v0.1.0 the first, 2026-11-07; v0.1.6 the relock of #14; v0.1.7 the release
  Dockerfile of #15; v0.1.8 its base pinned by digest, #17; v0.2.0 redo as a `/system` service, #19; v0.2.1 the relock of #22
  (tacplus 2.6.17 pinned); v0.2.2 the patch of #20, the base upgraded at build; v0.2.3 the launcher pin of #23, whose
  image does not build (`ARG BASE_IMAGE` after the first `FROM`): v0.2.4, the hub's tag once #23's fix is merged, is
  the one to deploy; v0.2.5, the patch of #21; v0.2.7, the patch of #28, once it is merged and the gates pass on
  main); tacplus floor 2.8 (#28; 2.7 from #21, 2.6 from #8), pinned by tacplus.lock (tacplus 2.8.0 and its
  `build:2.8.0` image by digest, sha256:2b40f0b3…), whose chassis reads its bootstrap config and projected token
  file from config, not the environment (tacplus#262)
- **Works:** the build pipeline (gitlab.com/tacplus-dev/build) on every land: `just gates` (justfile: generate with
  the pinned tacplus, `cargo build --all-targets --locked`, `cargo test --locked`) and the security checks, whose
  cargo-deny reads deny.toml (the generated crates clarified Apache-2.0 until the pin has tacplus#368's fix) (#11).
  The service, a `/system` service (`spiffe://<td>/system/services/redo`, #19), tested in process (#1): `redolog.Redo` `Append` (seq order per tenant, LOCAL ack after
  fsync, REMOTE ack once the second site has it, MEMORY refused) and `Replay` (snapshot then tail); compaction
  (never past what the second site acked); tenant isolation by the caller's verified tid in its `/tenants/<tid>` namespace (never a request field: redolog's
  `tenant` fields are reserved since tacplus 2.7; `/system` callers refused), logs keyed by trust domain + tid; `redo.RedoSite`
  `Append`, accepted only from `/system` redo (shipping, resends and gaps, catch-up after an outage or a restart);
  tenant deletion from kernel's tid tombstones, at both sites, idempotent; the deletion shipped to the second site
  carries its tombstone's `trace_id`, kept on disk until the second site acks it (#10); each operation's shipment
  carries its `RedoAppend`'s `trace_id` (field 200 since tacplus 2.7), kept in its tail frame, at both sites (#21). The tests wait on one
  60 s `DEADLINE`, so a write-back backlog after a compile does not fail the gates (#7).
  The release [Dockerfile](Dockerfile), built for linux/amd64 and linux/arm64 in one buildx build (the binary the gates
  cross-build per platform, static musl with cargo-zigbuild, `bin/redo-linux-<arch>`, copied by `${TARGETARCH}`; base
  `debian:trixie-slim` pinned by digest (#17) and upgraded at build from snapshot.debian.org's 20261206T000000Z of trixie,
  trixie-updates and trixie-security, failing below libzstd1 1.5.7+dfsg-1+deb13u1 (CVE-2026-124851, #20) and libssl3t64,
  openssl-provider-legacy and openssl 3.5.10-1~deb13u1 (CVE-2026-107494, CVE-2026-124709, #31), 65532:65532, `HEALTH_PORT=8444`
  with no `HEALTH_CA` under the launcher release v0.1.0 pinned by sha256, whose probe is plaintext, not the fleet's
  pre-launcher#7 build that probed TLS and killed redo every 5 minutes on seatrials (#23)), checked by tests/release.rs
  in the gates (#15), every `FROM` by digest (#16), every expansion against Docker's ARG scoping too; the gates never build the image itself.
  The release scan reads that base digest with tacplus-dev/looper#398: `security-exceptions.yaml` accepts its
  OpenSSL and libzstd1 findings (CVE-2026-107494, CVE-2026-124709, CVE-2026-124851) there until 2026-12-31 (#31).
- **Released / deployed:** nowhere yet.
- **Known gaps:** no deployed second site: a `DURABILITY_REMOTE` append is refused (FAILED_PRECONDITION) until the
  cross-deployment link (tacplus#204, #1 step 2). No published image or GitHub release yet (#2): the Dockerfile exists (#15), not the release workflow. Never run in a fleet: the
  kernel `ConfigState.tenant_ids` watch and the generated authorizer are exercised only by generation and
  compile, not end to end.
- **Blocked on:** tacplus-dev/tacplus#204 (the link between sites, #1 step 2).
