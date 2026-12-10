//! The release image (Dockerfile, #15), read against what the release hands it: the binaries the gates
//! cross-build, one per platform, at bin/redo-linux-<arch> (justfile: release-binaries), and the build args
//! VERSION, VCS_REF and TARGETARCH, for linux/arm64 and linux/amd64 in one buildx build. A pipeline may also hand
//! in a launcher beside the Dockerfile, launcher-linux-<arch>, which the image does not take: it pins its own
//! launcher release (#23).

use std::path::{Path, PathBuf};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: impl AsRef<Path>) -> String {
    let path = root().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The Dockerfile's instructions, one per entry: comments and blank lines dropped, continuations joined.
fn instructions() -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for line in read("Dockerfile").lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        match t.strip_suffix('\\') {
            Some(part) => {
                cur.push_str(part.trim_end());
                cur.push(' ');
            }
            None => {
                cur.push_str(t);
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    out
}

fn with(keyword: &str) -> Vec<String> {
    let prefix = format!("{keyword} ");
    instructions().into_iter().filter(|i| i.starts_with(&prefix)).collect()
}

fn has(want: &str) {
    let all = instructions();
    assert!(all.iter().any(|i| i == want), "no instruction {want:?} in {all:#?}");
}

#[test]
fn layers_the_prebuilt_binary_on_the_base_and_compiles_nothing() {
    // A public base by default (the binary is static musl); a fleet may hand in its own.
    assert_eq!(
        with("FROM"),
        ["FROM scratch AS launcher", "FROM ${BASE_IMAGE}"],
        "the launcher's release, then the image from the base argument"
    );
    // The default pinned by digest (#17): the tag alone names whatever it is the day of the build.
    let all = instructions();
    let base = all.iter().position(|i| {
        i.strip_prefix("ARG BASE_IMAGE=debian:trixie-slim@sha256:")
            .is_some_and(|d| d.len() == 64 && d.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    });
    // Before the first FROM, which makes it global: after one it is that stage's, and FROM ${BASE_IMAGE} blank.
    let from = all.iter().position(|i| i.starts_with("FROM "));
    assert!(
        base.is_some() && base < from,
        "ARG BASE_IMAGE=debian:trixie-slim@sha256:<digest> before the first FROM: {all:#?}"
    );
    has("COPY bin/redo-linux-${TARGETARCH} /usr/local/bin/redo");
    for i in with("RUN") {
        assert!(!i.contains("cargo") && !i.contains("rustc"), "the image compiles: {i}");
    }
}

/// Every `FROM`, its build arguments read at their defaults, names its image by digest (#16; the decision
/// security-gates-ship-only-2026-11-23, point 2: immutable tags only), so a rebuild of the same commit ships the
/// same base. `scratch` is no image, so nothing to pin. Nightly maintenance moves the digest (tacplus-dev/looper#234).
#[test]
fn every_base_is_pinned_by_digest() {
    let all = instructions();
    let defaults: Vec<(String, String)> = all
        .iter()
        .filter_map(|i| i.strip_prefix("ARG "))
        .filter_map(|a| a.split_once('='))
        .map(|(k, v)| (format!("${{{}}}", k.trim()), v.trim().to_string()))
        .collect();
    let froms = with("FROM");
    assert!(!froms.is_empty(), "no FROM in {all:#?}");
    for from in froms {
        let mut image = from["FROM ".len()..]
            .split_whitespace()
            .find(|w| !w.starts_with("--"))
            .unwrap_or_default()
            .to_string();
        for (arg, value) in &defaults {
            image = image.replace(arg, value);
        }
        if image == "scratch" {
            continue;
        }
        let (tagged, digest) = image.split_once("@sha256:").unwrap_or((image.as_str(), ""));
        let hex = digest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        assert!(
            tagged.contains(':') && digest.len() == 64 && hex,
            "{from} is {image}, not <image>:<tag>@sha256:<digest>"
        );
    }
}

/// The `${NAME}`s an instruction names (Docker's own expansion: `$NAME` and `${NAME:-default}` forms included).
fn variables(instruction: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = instruction;
    while let Some(n) = rest.find('$') {
        rest = &rest[n + 1..];
        let braced = rest.starts_with('{');
        let name: String = rest[usize::from(braced)..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() {
            out.push(name);
        }
    }
    out
}

/// The build args Docker defines in every scope without an ARG (its automatic platform args).
const AUTOMATIC: [&str; 8] = [
    "TARGETPLATFORM",
    "TARGETOS",
    "TARGETARCH",
    "TARGETVARIANT",
    "BUILDPLATFORM",
    "BUILDOS",
    "BUILDARCH",
    "BUILDVARIANT",
];

/// Docker's ARG scoping: an ARG before the first FROM is global, seen by the FROMs only (with its default, which
/// a FROM needs when nobody hands the arg in); an ARG after a FROM belongs to that stage alone. v0.2.3 declared
/// `ARG BASE_IMAGE=…` after #23's `FROM scratch AS launcher`, so it was the launcher stage's, `FROM ${BASE_IMAGE}`
/// saw it blank and the fleet's image job failed ("base name (${BASE_IMAGE}) should not be blank"). The gates
/// never build the image, so this reads every expansion against the scope Docker gives it.
#[test]
fn every_variable_the_dockerfile_expands_is_declared_in_its_scope() {
    let all = instructions();
    let first = all.iter().position(|i| i.starts_with("FROM ")).expect("a FROM");
    let mut global: Vec<(String, bool)> = Vec::new();
    for i in &all[..first] {
        let decl = i.strip_prefix("ARG ").unwrap_or_else(|| panic!("only ARGs before the first FROM: {i}"));
        let (name, default) = decl.split_once('=').map_or((decl, false), |(n, d)| (n, !d.is_empty()));
        global.push((name.to_string(), default));
    }
    // Docker expands variables in these; a RUN's are its shell's, not Docker's.
    let expands = ["ADD ", "COPY ", "ENV ", "LABEL ", "USER ", "WORKDIR ", "EXPOSE ", "VOLUME ", "STOPSIGNAL "];
    let mut stage: Vec<String> = Vec::new();
    for i in &all[first..] {
        if i.starts_with("FROM ") {
            for v in variables(i) {
                assert!(
                    AUTOMATIC.contains(&v.as_str()) || global.iter().any(|(n, d)| *n == v && *d),
                    "{i}: {v} is not a global ARG with a default (an ARG before the first FROM): {all:#?}"
                );
            }
            stage.clear();
            continue;
        }
        if expands.iter().any(|k| i.starts_with(k)) {
            for v in variables(i) {
                assert!(stage.contains(&v), "{i}: {v} is not declared in its stage (ARG or ENV): {all:#?}");
            }
        }
        if let Some(decl) = i.strip_prefix("ARG ") {
            stage.push(decl.split('=').next().unwrap().to_string());
        } else if let Some(decl) = i.strip_prefix("ENV ") {
            stage.extend(decl.split_whitespace().filter_map(|kv| kv.split_once('=').map(|(k, _)| k.to_string())));
        }
    }
}

#[test]
fn installs_ca_certificates() {
    let run = with("RUN");
    assert!(
        run.iter().any(|i| i.contains("install -y --no-install-recommends ca-certificates")),
        "no ca-certificates in {run:#?}"
    );
}

/// The base tag lags Debian's security fixes (#20: trixie-slim 13.8 ships libzstd1 1.5.7+dfsg-1,
/// CVE-2026-124851; #31: and OpenSSL 3.5.9-1~deb13u1, CVE-2026-107494 and CVE-2026-124709), so the image
/// upgrades it at build from a dated snapshot of trixie, trixie-updates and trixie-security, the way gateway's
/// does (gateway#38, gateway#107), and fails below the fixed versions.
#[test]
fn upgrades_the_base_from_a_dated_snapshot_and_fails_below_the_fixed_versions() {
    let run = with("RUN");
    let upgrade = run
        .iter()
        .find(|i| i.contains("upgrade -y"))
        .unwrap_or_else(|| panic!("no apt-get upgrade in {run:#?}"));
    let snapshot = "http://snapshot.debian.org/archive/%s/";
    let at = upgrade
        .find(snapshot)
        .map(|n| &upgrade[n + snapshot.len()..])
        .unwrap_or_else(|| panic!("the upgrade is not from snapshot.debian.org: {upgrade}"));
    // A fixed date, one that carries the fixes: trixie-security had libzstd1's on 2026-11-24T21:57:23Z, and
    // OpenSSL 3.5.10-1~deb13u1 from 2026-12-04, and glibc 2.41-12+deb13u6 (CVE-2026-136270) from 2026-12-09
    // (in the snapshot of 20261210T000000Z).
    let date = &at[..at.find('/').expect("a snapshot date")];
    assert!(
        date.len() == 16 && date.as_bytes()[8] == b'T' && date.ends_with('Z') && date >= "20261210T000000Z",
        "the snapshot is not dated on or after 20261210T000000Z: {date}"
    );
    for suite in ["debian trixie ", "debian trixie-updates ", "debian-security trixie-security"] {
        assert!(upgrade.contains(suite), "the upgrade does not read {suite:?}: {upgrade}");
    }
    assert!(upgrade.contains("update") && upgrade.contains("--no-install-recommends"), "{upgrade}");
    assert!(upgrade.contains("dpkg --compare-versions"), "no floor in {upgrade}");
    // openssl is not in the slim base: ca-certificates brings it, so the floors are checked after its install.
    assert!(
        upgrade.find("install -y --no-install-recommends ca-certificates") < upgrade.find("for floor in "),
        "the floors are checked before ca-certificates is installed: {upgrade}"
    );
    for floor in [
        "libc6=2.41-12+deb13u6",
        "libzstd1=1.5.7+dfsg-1+deb13u1",
        "libssl3t64=3.5.10-1~deb13u1",
        "openssl-provider-legacy=3.5.10-1~deb13u1",
        "openssl=3.5.10-1~deb13u1",
    ] {
        assert!(upgrade.contains(&format!(" {floor}")), "no floor {floor} in {upgrade}");
    }
    assert!(upgrade.contains("exit 1"), "the floor does not fail the build: {upgrade}");
    assert!(upgrade.contains("rm -rf") && upgrade.contains("/var/lib/apt/lists/*"), "the lists stay: {upgrade}");
}

/// The launcher release the image pins, and its assets' sha256 (the release's checksums.txt).
const LAUNCHER_VERSION: &str = "v0.1.0";
const LAUNCHER_SHA256: [(&str, &str); 2] = [
    ("amd64", "903693ab56879b5a5b54779c3e20efa3ddd5f1269fb0c2274882befb7df69e0f"),
    ("arm64", "f07933da11e08812afa87d814ecbd187087f20c2af7f62d0c1d356754643ec16"),
];

#[test]
fn runs_under_the_launcher_probing_the_chassis_plaintext_health_port() {
    has(r#"ENTRYPOINT ["launcher"]"#);
    // The launcher probes plaintext unless given HEALTH_CA from v0.1.0 on (tacplus-dev/launcher#7); before it
    // (the commit the fleet's pins.yaml builds, c575e14) it spoke TLS to HEALTH_PORT, which the plaintext port
    // refuses, and the launcher killed redo every HEALTH_TIMEOUT (#23). So the image pins the release, each
    // platform's asset by its sha256, and never takes the launcher the pipeline puts beside the Dockerfile.
    has(&format!("ARG LAUNCHER_VERSION={LAUNCHER_VERSION}"));
    has("ARG LAUNCHER_VERSION");
    for (arch, sum) in LAUNCHER_SHA256 {
        has(&format!(
            "ADD --checksum=sha256:{sum} --chmod=755 \
             https://github.com/tacplus-dev/launcher/releases/download/${{LAUNCHER_VERSION}}/launcher-linux-{arch} \
             /launcher-linux-{arch}"
        ));
    }
    has("ARG TARGETARCH");
    let launchers: Vec<String> = instructions().into_iter().filter(|i| i.contains("/usr/local/bin/launcher")).collect();
    assert_eq!(
        launchers,
        ["COPY --from=launcher /launcher-linux-${TARGETARCH} /usr/local/bin/launcher"],
        "the image's launcher is not the pinned release's"
    );
    // The plaintext probe on the chassis's plaintext health_probe_port, never the TLS port 8443: no HEALTH_CA,
    // which would make it speak TLS to a port that answers plaintext.
    has(r#"ENV LAUNCH_CMD="redo" HEALTH_PORT=8444"#);
    let all = instructions();
    assert!(!all.iter().any(|i| i.contains("HEALTH_CA")), "HEALTH_CA makes the probe speak TLS to 8444: {all:#?}");
}

/// The generated grpcserver's default health_probe_port, which redo's config does not override.
#[test]
fn the_health_port_is_the_chassis_default() {
    let lib: PathBuf = ["target", "generated-sources", "model", "chassis", "grpcserver", "src", "lib.rs"]
        .iter()
        .collect();
    let src = read(lib);
    let body = src
        .split_once("fn default_health_probe_port()")
        .expect("the chassis has a default_health_probe_port")
        .1;
    let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];
    assert_eq!(body.trim(), "8444", "the chassis's plaintext health port moved: the Dockerfile's HEALTH_PORT must too");
}

#[test]
fn labels_the_version_and_the_revision_from_the_build_args() {
    has("ARG VERSION");
    has("ARG VCS_REF");
    let labels = with("LABEL").join(" ");
    for want in [
        r#"org.opencontainers.image.version="${VERSION}""#,
        r#"org.opencontainers.image.revision="${VCS_REF}""#,
        r#"org.opencontainers.image.source="https://github.com/tacplus-dev/redo""#,
    ] {
        assert!(labels.contains(want), "no label {want} in {labels}");
    }
}

#[test]
fn runs_as_a_fixed_non_root_user_that_owns_the_data_dir() {
    // A fixed UID/GID, so the operator's securityContext (runAsUser/runAsGroup 65532) can name it.
    let users = with("USER");
    assert_eq!(users, ["USER 65532:65532"]);
    let all = instructions();
    assert_eq!(
        all.iter().position(|i| i.starts_with("USER ")),
        all.len().checked_sub(2),
        "USER last but the ENTRYPOINT: {all:#?}"
    );
    // Config.data_dir's default (proto/services/redo.proto): writable by redo when no volume is mounted there.
    assert!(read("proto/services/redo.proto").contains(r#"(spec.default_string) = "/var/lib/redo""#));
    let run = with("RUN").join(" ");
    assert!(
        run.contains("--uid 65532") && run.contains("--gid 65532"),
        "no 65532 user and group: {run}"
    );
    assert!(run.contains("install -d -o 65532 -g 65532 -m 0700 /var/lib/redo"), "no /var/lib/redo for 65532: {run}");
}

#[test]
fn the_build_context_keeps_what_the_dockerfile_copies_and_drops_the_rest() {
    let ignore = read(".dockerignore");
    let lines: Vec<&str> = ignore.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    // The build tree (target/, CARGO_HOME at .cargo, .fleet) stays out of the context.
    for want in ["target/", ".cargo/", ".fleet/", ".git/"] {
        assert!(lines.contains(&want), "no {want} in .dockerignore: {lines:?}");
    }
    // The binaries the image copies (bin/redo-linux-<arch>) stay in it: nothing excludes bin/ or everything.
    for l in &lines {
        let pattern = l.trim_start_matches('/');
        assert!(
            !(pattern.starts_with("bin") || pattern.starts_with('*') || pattern == "."),
            "{l} keeps the binaries out of the context: {lines:?}"
        );
    }
    // The launcher the pipeline puts beside the Dockerfile is not the image's (#23): keep it out.
    assert!(lines.contains(&"launcher-linux-*"), "no launcher-linux-* in .dockerignore: {lines:?}");
}

/// The release builds linux/amd64 and linux/arm64 in one `docker buildx build` from what the gates built: a
/// binary the gates built for their runner's machine alone, copied by a path that is not per platform, would ship
/// in the other platform's image too and not run there, and the release refuses it (tacplus-dev/looper's
/// publish). So the image copies its platform's binary by `${TARGETARCH}`, and nothing else the gates built.
#[test]
fn copies_its_platforms_binary_by_targetarch() {
    let all = instructions();
    let copies: Vec<&String> =
        all.iter().filter(|i| i.starts_with("COPY ") || i.starts_with("ADD ")).filter(|i| !i.contains("--from=")).collect();
    let context: Vec<&String> = copies.iter().copied().filter(|i| !i.contains("://")).collect();
    assert_eq!(
        context,
        ["COPY bin/redo-linux-${TARGETARCH} /usr/local/bin/redo"],
        "the image copies from its context only its platform's binary: {all:#?}"
    );
    let arg = all.iter().position(|i| i == "ARG TARGETARCH");
    let copy = all.iter().position(|i| i.starts_with("COPY bin/redo-linux-"));
    let last_from = all.iter().rposition(|i| i.starts_with("FROM "));
    assert!(arg > last_from && arg < copy, "ARG TARGETARCH in the last stage before the binary's COPY: {all:#?}");
}

/// The gates build what the image copies: both platforms' static binaries, cross-built with cargo-zigbuild (the
/// build image carries it and zig), each put at the path the Dockerfile reads for its TARGETARCH.
#[test]
fn the_gates_build_the_binary_for_both_platforms() {
    let justfile = read("justfile");
    let gates = justfile
        .lines()
        .find(|l| l.starts_with("gates:"))
        .unwrap_or_else(|| panic!("no gates recipe in {justfile}"));
    assert!(gates.split_whitespace().any(|d| d == "release-binaries"), "the gates do not build the binaries: {gates}");
    let recipe = justfile
        .split_once("\nrelease-binaries:")
        .map(|(_, r)| r.split("\n\n").next().unwrap())
        .unwrap_or_else(|| panic!("no release-binaries recipe in {justfile}"));
    assert!(recipe.contains("set -euo pipefail"), "a failed build must fail the gates: {recipe}");
    assert!(recipe.contains("cargo zigbuild --release --locked --target \"$triple\""), "{recipe}");
    for (arch, triple) in [("amd64", "x86_64-unknown-linux-musl"), ("arm64", "aarch64-unknown-linux-musl")] {
        assert!(recipe.contains(&format!("{arch}={triple}")), "no {arch} build for {triple}: {recipe}");
    }
    assert!(recipe.contains(r#"cp "target/$triple/release/redo" "bin/redo-linux-$arch""#), "{recipe}");
    // The binaries are the gates' outputs, never committed.
    assert!(read(".gitignore").lines().any(|l| l.trim() == "bin/"), "bin/ is not ignored");
}
