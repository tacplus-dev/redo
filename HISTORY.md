# History: redo

Append-only: add entries at the end, never edit or remove one (CI enforces it). One line each:
`- <YYYY-MM-DD> <who: looper|agent|jody> <kind: issue|decision|release|deploy> <one line> (<links>)`

- 2026-10-30 looper issue Gates fail on main: Cargo.lock is stale for tacplus 2.5.3's generated chassis (cargo build --locked) (#4, 01738a8)
- 2026-11-02 looper issue Gates fail on main: Cargo.lock is stale for tacplus 2.5.6's generated chassis (digest 0.11 stack) (#5, 9db1edf)
- 2026-11-05 looper issue Trace propagation: the shipper's RedoSite.Append call lacks its // trace: unrelated: marker (src/ship.rs) (#6, 30270ad)
- 2026-11-08 looper issue tacplus floor 2.5 is behind the latest released line (2.6): move the floor to 2.6 and commit tacplus.lock (#8)
- 2026-11-14 looper release v0.1.2 (https://github.com/tacplus-dev/redo/releases/tag/v0.1.2)
- 2026-11-14 looper issue redo has no justfile: every build fails with no gates recipe (#11, 1df0772)
- 2026-11-14 looper release v0.1.3 (https://github.com/tacplus-dev/redo/releases/tag/v0.1.3)
- 2026-11-14 looper issue Trace propagation: a tenant's deletion is shipped to the second site without its kernel tombstone's trace_id (src/ship.rs) (#10, 6f6d3cf)
- 2026-11-16 looper issue Pin the build: floor 2.6 and a committed tacplus.lock, so the build pipeline and its security checks run on this repository (#9)
- 2026-11-16 looper issue Gates fail intermittently on main: service tests' 5 s deadlines are missed while fsync waits on a write-back backlog (#7)
- 2026-11-22 looper issue Pinned images behind their lines: relock (tacplus.lock: tacplus 2.6.1 → 2.6.13, and 1 more) (#13)
- 2026-11-23 looper release v0.1.6 (https://github.com/tacplus-dev/redo/releases/tag/v0.1.6)
- 2026-11-23 looper issue Pinned images behind their lines: relock (tacplus.lock: tacplus 2.6.13 → 2.6.14, and 1 more) (#14)
- 2026-11-23 looper release v0.1.7 (https://github.com/tacplus-dev/redo/releases/tag/v0.1.7)
- 2026-11-23 looper issue No Dockerfile: the fleet's image build (fleet-seatrials) fails for redo (#15)
- 2026-11-25 looper release v0.1.8 (https://github.com/tacplus-dev/redo/releases/tag/v0.1.8)
- 2026-11-25 looper issue Pinned images behind their lines: relock (Dockerfile: debian:trixie-slim → debian:trixie-slim) (#17)
- 2026-11-28 looper issue redo as a /system service on tacplus 2.6.16, released (no restore tenant) (#19)
- 2026-11-28 looper issue Pinned images behind their lines: relock (tacplus.lock: tacplus 2.6.14 → 2.6.16, and 1 more) (#18)
- 2026-11-29 looper release v0.2.1 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.1)
- 2026-11-29 looper release v0.2.2 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.2)
- 2026-11-29 looper issue Pinned images behind their lines: relock (tacplus.lock: tacplus 2.6.16 → 2.6.17, and 1 more) (#22)
- 2026-11-29 looper issue Release image ships libzstd1 1.5.7+dfsg-1 (CVE-2026-124851 HIGH): the trixie-slim base lags Debian's fix and the Dockerfile never upgrades it (#20)
- 2026-11-30 looper issue redo-0 is killed by its launcher on seatrials: the health probe speaks TLS to 127.0.0.1:8444, which answers plaintext (#23)
- 2026-12-01 looper release v0.2.0 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.0)
- 2026-12-01 looper release v0.2.3 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.3)
- 2026-12-01 looper release v0.2.4 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.4)
- 2026-12-02 looper issue Release image base pinned by digest, not the floating tag (#16)
- 2026-12-01 looper issue tacplus floor 2.6 is behind the latest released line (2.7): move the floor to 2.7 once build:2.7 is published (#21)
- 2026-12-02 looper release v0.2.5 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.5)
- 2026-12-02 looper release v0.2.6 (https://github.com/tacplus-dev/redo/releases/tag/v0.2.6)
- 2026-12-07 agent issue Cargo.lock: serde_json 1.0.154 -> 1.0.157 (RUSTSEC-2026-0649, -0650) and curve25519-dalek 5.0.0 -> 5.1.0 (RUSTSEC-2026-0620), lockfile-only (https://rustsec.org/advisories/RUSTSEC-2026-0620)
- 2026-12-08 looper issue The gates cross-build the release binary per platform (cargo-zigbuild, musl) to bin/redo-linux-<arch>, which the Dockerfile COPYs by TARGETARCH: the first release run refused target/release/redo (tacplus-dev/looper#287)
- 2026-12-08 looper issue tacplus pinned to main at 5e7e5901 (its main release) instead of the tag 2.8.0, with the main-built build image 20261207-5728ae2: the release cycle pins a tacplus main build (rule 5), and the fleet refuses a release built with another tacplus than main's (fleet-seatrials ci/releases.sh, D4) (tacplus-dev/tacplus#1169)
- 2026-12-08 project looper tacplus.lock: tacplus main commit 5e7e5901 → 591a2681 (the chassis: Go pool drops its active endpoint when none is routable, Rust static pool keeps redialing endpoints down at startup, Rust/Java keep the refresh token across renewals: tacplus#1246, #1248, #1249); build image unchanged
- 2026-12-09 project looper Cargo.lock: serde, serde_core, serde_derive 1.0.229 → 1.0.230 (1.0.229 was yanked on crates.io on 2026-12-08: the release scan's cargo-deny fails a yanked crate); nothing else moved
- 2026-12-10 project looper Dockerfile: glibc CVE-2026-136270 (libc6/libc-bin 2.41-12+deb13u4 in the base debian:trixie-slim 8aa5a7bf, unrebuilt): the release stage upgrades from the 20261210 snapshot (trixie-security's 2.41-12+deb13u6, DSA-6693-1) and fails below libc6 2.41-12+deb13u6; a base-digest exception under gateway#75's rule (expires 2026-12-31) because the scan reads the FROM
- 2026-12-10 project looper: pin tacplus main 4437592c (tacplus#1256: the explicit tenant settings-write grant; stratum's contract now declares its SliceWriter, which an older tacplus cannot read); build image unchanged.
- 2026-12-11 project looper: tacplus pin → main d235a070 (#1261 no network write on fleet config roots, #1260 flock purge) and build image 20261211-b087e16 (go1.27.5, x/net 0.64.0; tacplus#1169)
- 2026-12-11 project looper: launcher v0.1.0 → v0.1.1 (launcher 50b47a5: go1.27.5, x/net 0.64.0; v0.1.0 carried go1.27.4's GO-2026-7037/7038/7039/7049/7051/7052; tacplus#1169)
- 2026-12-11 project looper: tacplus pin → main 6c553eec, tacplus's release commit (same compiler as d235a070; D4 matches records by exact commit; tacplus#1169)
- 2026-12-11 project looper: tacplus pin → main 7fcf10b4, the rustls 0.23.49 builder fix (D4 matches records by exact commit; tacplus#1169)
- 2026-12-12 project looper: tacplus pin → main b02000fe, the post-acceptance batch (kernel#35 tid, #1259, #132 trace publisher import, #1038; tacplus#1169)
- 2026-12-13 project looper: tacplus pin → main 987bf3cd (#1038: the fleet build table from registry declarations; the fleet release check wants records built with tacplus's release record)
