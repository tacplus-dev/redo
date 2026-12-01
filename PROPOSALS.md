# Proposals: redo

Written by loopers. Each proposal: what, why, links. Jody promotes accepted ones into ROADMAP.md (via an agent);
the looper then marks it `promoted` or `declined` here with the date.

## Open
- **Seed a second site from a snapshot** (2026-10-28, #1): `RedoSite` ships operations only, so a second site can
  only receive what is still in the tail. The local site never folds an operation the second site has not acked,
  but a log compacted while no second site was configured (every deployment until tacplus#204), or a second site
  that lost its volume, can never catch up: the shipper logs it, stops shipping the tenant, and fails its
  `DURABILITY_REMOTE` acks (FAILED_PRECONDITION) rather than leave them waiting. A snapshot shipment (the
  tenant's live entries at a seq, replacing the copy) closes that. It is a change to the `RedoSite` contract, so it
  wants a decision before step 2 of #1.
- **Bind `source_trust_domain` to the caller's verified trust domain** (2026-10-28, #1): today the receiving site
  refuses its own trust domain and any caller but the `/system` `redo` (#19), but such a caller could still ship (and
  delete) under another deployment's trust domain. With tacplus#204 the
  caller's identity carries its deployment's trust domain, and the receiving site should refuse a shipment that
  names another.
- **Formal verification of the log's framing and recovery** (2026-10-28, #1): src/store.rs's torn-tail and
  compaction recovery is tested by example; a Kani harness over frame parsing (tacplus-images record: Kani is in the
  build image) would cover every cut point.
- **Drop deny.toml's license clarifications** (2026-11-14, #11): tacplus 2.6.1 writes no `license` into the
  manifests of the crates it generates, so the security job's cargo-deny fails each as `unlicensed`
  (tacplus-dev/tacplus#368). `deny.toml` clarifies the 22 generated crates as Apache-2.0 (the header
  `tacplus.yaml` puts on every generated file) over looper-scan's default policy, copied. Once `tacplus pin` moves
  tacplus.lock to a release whose manifests declare their license (#368's backport to the 2.6 line), delete
  the clarifications; if looper-scan's default policy changes meanwhile, `deny.toml`'s copy must follow it.
  (Nightly scan 2026-11-17: #368 is still open, and no 2.6 release carries it yet: v2.6.4, published 2026-11-08,
  holds only #313's trace_id backport; the line is at v2.6.13. `deny.toml`'s comment naming "2.6.4" is wrong the
  same way, so correct it when the clarifications go.)
- **Pin the image's base by digest and upgrade it at build** (2026-11-23, #15): the Dockerfile's default
  `BASE_IMAGE` is the `debian:trixie-slim` tag, as #15 asked (oauth's form), so each build takes whatever the tag
  is that day, and the tag lags Debian's security fixes (gateway#38, llmproxy#62: zlib1g CVE-2026-85091). gateway
  and llmproxy pin `debian:trixie-slim@sha256:…` and `apt-get upgrade` (gateway from a dated snapshot, for a
  reproducible digest). Doing the same here wants the default to carry a digest and tests/release.rs to require one.
  (2026-11-25, #17: the default now carries the digest, `debian:trixie-slim@sha256:8aa5a7bf…`, and tests/release.rs
  requires one; the nightly relock moves it. The `apt-get upgrade` at build is still open.) (Nightly scan
  2026-11-29: it is now a bug, #20: the pinned base ships libzstd1 below Debian's fix for CVE-2026-124851, HIGH.)
  (2026-11-29, #20: done: the Dockerfile upgrades the base from snapshot.debian.org's trixie, trixie-updates and
  trixie-security at 20261128T000000Z and fails the build below libzstd1 1.5.7+dfsg-1+deb13u1, as gateway does.
  Left: once the nightly relock moves the digest to a `trixie-slim` that carries the fix, drop the floor and its
  check in tests/release.rs; move the snapshot date with each later floor.)
- **Scan the release image, not only the build's outputs** (2026-11-29, #20): the build pipeline's security
  checks (gitlab.com/tacplus-dev/build) ran trivy over the build's outputs but never over the Dockerfile's base, so
  CVE-2026-124851 in libzstd1 reached main and only the nightly scan found it. Running trivy over the base plus
  the Dockerfile's upgrade (or over the image built from it) in the security checks would catch this kind of lag
  on the land that brings it. That is a change to the build pipeline, so it is that repository's to take up.
- **ROADMAP.md "Now" to the floor in force** (2026-11-16, #9): #9's change 4 asks for it, but a looper's land that
  touches ROADMAP.md is refused unless the issue's own text says it is at Jody's request (tacplus-dev/looper#123),
  and #9's does not, so this is for an agent at Jody's request (or for the looper, once #9's body says so). "Now"
  still reads "Unreleased; no code yet (README and LICENSE only). On the Stratum critical path: tacplus#163 → #1 →
  stratum#2." The line in force: "Released as source tags on main, v0.1.0 (2026-11-07) to v0.1.3 (2026-11-14); no
  image yet (#2). tacplus floor 2.6, pinned at 2.6.1 by tacplus.lock (#8, #9); every land and build runs `just
  gates` and the security checks in the pinned build image (gitlab.com/tacplus-dev/build, #11). The second site
  waits on tacplus#204 (#1 step 2)."
- **Unmaintained crates in the generated chassis' dependency tree** (2026-11-16, #9): the build pipeline's
  security checks (cargo-deny and osv-scanner) report four advisories against Cargo.lock, all severity UNKNOWN,
  none failing the policy: RUSTSEC-2025-0012 `backoff` 0.4.0 and RUSTSEC-2024-0384 `instant` 0.1.13 (through
  `backoff`), both pulled by the generated `httpclient`; RUSTSEC-2025-0134 `rustls-pemfile` 2.2.0, pulled by
  `httpclient` and `servicemanager`; RUSTSEC-2024-0449 `unsafe-libyaml` 0.2.11 (through `serde_yaml`), pulled by
  `grpcconfig`, `grpcserver` and the generated types crate. None is a dependency of redo's own (Cargo.toml): they
  are the chassis crates tacplus generates, so the fix is in tacplus (replace `backoff`, `rustls-pemfile` with
  `rustls-pki-types`' parser, `serde_yaml` with a maintained fork), after which `tacplus pin` to the release that
  carries it moves Cargo.lock here. Until then they are accepted as they stand: a `security-baseline.json`
  (`looper-scan baseline`) would record them, but they are already not new to the checks and block nothing.
  (Nightly scan 2026-11-21: a fifth, RUSTSEC-2026-0543 `chrono` 0.4.45 unmaintained, severity UNKNOWN, no fixed
  version, not blocking, pulled only by the generated `logger` crate; cargo-deny and osv-scanner both report it, and
  a local `osv-scanner scan source --lockfile Cargo.lock` shows the same five. The fix goes in tacplus the same
  way: the generated `logger` moves to `time` or `jiff`.)
  (Nightly scan 2026-11-23, on the report of 43f3f78's land build, whose Cargo.lock is HEAD's: `backoff` and
  `instant` are gone since the relock of #13; three unmaintained remain (`unsafe-libyaml`, `rustls-pemfile`,
  `chrono`). New in the report: RUSTSEC-2026-0592 (GHSA-hrj5-67jp-wqp9), `url` 2.5.8, a stack overflow in
  `Url::origin()` on nested `blob:` URLs, fixed in 2.5.9; severity UNKNOWN, not blocking, so not filed. `url` comes
  in through `reqwest`, `tower-http` and the generated `service_im`; redo's own src never calls `Url::origin`.
  `cargo update -p url --precise 2.5.9` would clear it; a `tacplus pin` that moves Cargo.lock may do so too.)
  (Nightly scan 2026-11-30, on the report of 31ceed8's land build, whose Cargo.lock is HEAD's 3b429aa: the same
  four. A local `osv-scanner scan source --lockfile Cargo.lock` adds RUSTSEC-2026-0620, published
  2026-11-29T12:00Z, after that build's advisory db: `curve25519-dalek` 5.0.0, wrong scalar multiplication on the
  AVX-512 backend only (at worst a valid ed25519 signature under an attacker-chosen key reads as invalid), fixed in
  5.1.0; severity UNKNOWN, not blocking, so not filed. It comes in through `ed25519-dalek`, pulled by the
  generated `jwk`, `key` and `token`. 5.0.0 picks that backend only when built with
  `--cfg curve25519_dalek_backend="avx512"` or `target_feature=+avx512ifma,+avx512vl` (or `-C target-cpu=native`
  on such a CPU), and nothing in redo's build sets either. `cargo update -p curve25519-dalek --precise 5.1.0` would
  clear it.)
  (2026-12-01, #21: the move to tacplus 2.7.2 drops `serde_yaml` and `unsafe-libyaml`, `rustls-pemfile` and `chrono`
  from Cargo.lock, and takes `url` 2.5.9. Of the five, none is left in the lock; `curve25519-dalek` is as it was.)
- **One launcher pin for the fleet and the images** (2026-11-30, #23): fleet-seatrials' `images/pins.yaml` still
  builds `launcher_commit` c575e14 (before launcher#7, whose probe speaks TLS with any certificate) and its
  `service.cloudbuild.yaml` puts it beside every service's Dockerfile. redo took it until #23, which pins the
  v0.1.0 release by sha256 in the Dockerfile (as kernel and eventbus do) and ignores the pipeline's copy. Each
  image now moves its own launcher pin, and the fleet still builds and hands over one nobody should take. A
  launcher line the fleet lock resolves (or `pins.yaml` naming the release) would move every image at once.
  The roadmap holds this already: tacplus-dev/roadmap suggestions/2026-11-17-launcher-is-pinned-by-release-in-every-image-that-runs-it-and-the-move-to-v0-1-0-brings-the-probe-s-port.md.
- **A smoke check of the image under its launcher** (2026-11-30, #23): tests/release.rs reads the Dockerfile; no
  check runs the image and waits past `HEALTH_TIMEOUT` for the launcher to keep redo up and `SERVING`. That is
  what failed on seatrials, and only a deploy showed it. A build-image job with a container runtime could run it
  with `HEALTH_INTERVAL=1s HEALTH_TIMEOUT=5s` (eventbus#46 proposes the same).
- **Build the release image in the gates** (2026-11-30, #23): v0.2.3 was tagged on green gates with a Dockerfile
  that does not build (`ARG BASE_IMAGE` after #23's first `FROM`, so `FROM ${BASE_IMAGE}` was blank); only the
  fleet's image job found it. tests/release.rs now reads every expansion against Docker's ARG scoping, but it is
  a parse, not BuildKit. The build image has no container runtime, so `docker build --check` (or a full build of
  the Dockerfile against a stub binary) needs a build-pipeline job that has one (gitlab.com/tacplus-dev/build),
  for every service's Dockerfile at once.
- **The floor to 2.8** (2026-12-01, #21): #21 moved the floor to 2.7 (v2.7.2), as it asked, but v2.8.0 was
  released the same day with `build:2.8` published (sha256:2b40f0b3…), so the floor is behind the latest line
  again. The nightly scan files it, as it filed #8 and #21; the move is the same: `tacplus.yaml`, `tacplus pin`,
  the rust section of proto/dependencies.yaml from tacplus's example at that tag, and Cargo.lock as the pinned image
  resolves it.
- **Replay with each operation's `trace_id`** (2026-12-01, #21): since 2.7 `RedoReplayEntry` carries field 200
  too, and each tail frame keeps its append's `trace_id` (#21), so a replay could hand it back with the operation
  (a snapshot's entries have none: a fold has no one trace). Nothing reads it yet; Stratum's replay would decide.
- **Drop deny.toml's license clarifications now** (2026-12-01, #21): tacplus#368 is closed and the pin is on
  the 2.7 line, so the generated crates' manifests may declare their license now; check the generated
  Cargo.toml files in the pinned image and delete the clarifications (the entry above) if they do.

## Promoted / declined
- **Ship each operation with its append's `trace_id`** (2026-11-15, nightly scan; done 2026-12-01, #21): tacplus
  2.7 gives every generated message `trace_id` (field 200, tacplus#327), `RedoAppend`'s included. Each operation's
  tail frame keeps its append's `trace_id` (`ShippedOperation` already had the field, so the frame format did not
  change), its `Shipment` to the second site carries it (after a restart too), and the second site keeps it in its
  own frame; tests in src/service_tests.rs and src/store_tests.rs assert it. The shipper's `// trace: unrelated:`
  marker stays only on opening the stream, which no one request causes.
- **redo as a `/system` service on tacplus 2.6.16, released** (2026-11-28, #19; approved for Jody 2026-11-28, built
  2026-11-28, #19): `tenant_owned`/`pinned_tenant` and `RESTORE_TID` gone; a log's tenant is the caller's verified
  `tid` claim (tacplus 2.6.16: the namespace `/tenants/<name>` never names the tid), `RedoAppend.tenant` and
  `RedoReplayRequest.tenant` ignored; `RedoSite.Append` has no route field (`Shipment` field 1 reserved) and takes
  shipments only from `/system` `redo`; `tacplus.lock` at 2.6.16 (folding in #18); released as v0.2.0 (a new
  identity and a changed `RedoSite`: breaking, so a minor on the 0.x line). Still open: ROADMAP.md's "Now" and
  "Not doing" (a tenant service of `restore`) contradict the decision and need an agent at Jody's request.
- **The gates in CI** (2026-10-28, #1; done 2026-11-14, #11): `tacplus build` resolves `depends: kernel` through
  the private tacplus-dev/registry, which a workflow's own token cannot read, so the gates ran only where tacplus had
  GitHub credentials (the looper). The build pipeline of decisions/builds-in-containers-2026-11-03.md
  (gitlab.com/tacplus-dev/build) now runs `just gates` on every land and build of redo, in the pinned `build_image`,
  reading the registry through the read-only tacplus-reader app; the first green run is #11's.
