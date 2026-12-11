# redo Release Image
# Layers the pre-built redo binary onto a minimal runtime image. It compiles
# nothing: the gates cross-build the static musl binary for both platforms the
# release builds in one buildx build (linux/amd64 and linux/arm64; justfile:
# release-binaries) to bin/redo-linux-<arch>, and the image copies its
# platform's by TARGETARCH, the RUN steps running under QEMU for a platform the
# builder is not. tests/release.rs checks this file.

# Every service runs under the launcher (github.com/tacplus-dev/launcher): PID 1
# that forwards signals, propagates the exit code, and kills a deadlocked child
# on gRPC health. It is the pinned release LAUNCHER_VERSION, downloaded from its
# GitHub release and verified against that release's checksums.txt (the sha256
# on each ADD below): a mismatch fails the build. To move it, change the version
# and both sha256s together. Not the launcher the fleet's pipeline puts beside
# this file: that one is built from the commit its images/pins.yaml names, and
# before v0.1.0 (launcher#7) its probe spoke TLS to HEALTH_PORT, which the
# plaintext port refuses, so it killed redo every HEALTH_TIMEOUT (#23).
ARG LAUNCHER_VERSION=v0.1.1

# The base is a build argument: a fleet may hand in its own hardened base, the
# default is the public one (the static binary needs no libc of it), pinned by
# digest (#17): the nightly relock moves it to the tag's newest. Declared
# before the first FROM, so it is global and FROM ${BASE_IMAGE} sees it: after
# a FROM it would be that stage's alone, and the base blank (v0.2.3, #23).
ARG BASE_IMAGE=debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0

# Both platforms' launchers, each verified; the image copies its own platform's
# (COPY --from=launcher below), as kernel's does.
FROM scratch AS launcher
ARG LAUNCHER_VERSION
ADD --checksum=sha256:f1c6685461b798eb5fc438e87db1012afccef77256d40bd8879078881a6c1a88 --chmod=755 \
    https://github.com/tacplus-dev/launcher/releases/download/${LAUNCHER_VERSION}/launcher-linux-amd64 \
    /launcher-linux-amd64
ADD --checksum=sha256:34a6a263673fd53f7c55a0520068b0f218a6b8c35bcb6d18fa949808e01c3119 --chmod=755 \
    https://github.com/tacplus-dev/launcher/releases/download/${LAUNCHER_VERSION}/launcher-linux-arm64 \
    /launcher-linux-arm64

FROM ${BASE_IMAGE}

ARG VCS_REF
ARG VERSION

LABEL org.opencontainers.image.authors="Jody Scott <jody@thescottsweb.com>" \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.revision="${VCS_REF}" \
      org.opencontainers.image.source="https://github.com/tacplus-dev/redo" \
      org.opencontainers.image.vendor="tacplus.dev" \
      org.opencontainers.image.title="redo" \
      org.opencontainers.image.description="Durability for every tenant's Stratum, and its copy at a second site"

# The chassis talks TLS to kernel: ca-certificates is not in the slim base.
# The base tag lags Debian's fixes (13.8's ships libzstd1 1.5.7+dfsg-1,
# CVE-2026-124851, and OpenSSL 3.5.9-1~deb13u1, CVE-2026-107494 and
# CVE-2026-124709): upgrade it from trixie, trixie-updates and trixie-security
# as snapshot.debian.org dated them, so every build installs the same packages
# (trixie-security's libzstd1 deb13u1 and OpenSSL 3.5.10-1~deb13u1, the openssl
# ca-certificates brings with it included), fail the build below the fixed
# versions (#20, #31, as gateway#38 and gateway#107 do), and drop what apt and
# dpkg write (lists, caches, logs). Drop a floor once the relocked digest
# carries its fix.
RUN printf 'deb [check-valid-until=no] http://snapshot.debian.org/archive/%s/20261210T000000Z/ %s main\n' \
      debian trixie debian trixie-updates debian-security trixie-security > /tmp/snapshot.list \
 && apt="apt-get -qq -o Dir::Etc::SourceList=/tmp/snapshot.list -o Dir::Etc::SourceParts=/nonexistent -o Acquire::Retries=3" \
 && $apt update \
 && DEBIAN_FRONTEND=noninteractive $apt upgrade -y --no-install-recommends \
 && DEBIAN_FRONTEND=noninteractive $apt install -y --no-install-recommends ca-certificates \
 && for floor in libc6=2.41-12+deb13u6 libzstd1=1.5.7+dfsg-1+deb13u1 libssl3t64=3.5.10-1~deb13u1 openssl-provider-legacy=3.5.10-1~deb13u1 openssl=3.5.10-1~deb13u1; do \
      have="$(dpkg-query -W -f='${Version}' "${floor%%=*}")"; \
      dpkg --compare-versions "$have" ge "${floor#*=}" \
        || { echo "${floor%%=*} $have is older than ${floor#*=} (#20, #31)" >&2; exit 1; }; \
    done \
 && $apt clean \
 && rm -rf /tmp/snapshot.list /var/lib/apt/lists/* /var/cache/apt/*.bin /var/log/apt/* /var/log/dpkg.log \
      /var/log/alternatives.log /var/cache/debconf/*-old /var/lib/dpkg/*-old

# redo needs no root. It runs as a fixed UID/GID, not a useradd default, so the
# operator's securityContext (runAsUser/runAsGroup 65532) can name it. It owns
# /var/lib/redo, Config.data_dir's default (proto/services/redo.proto), where
# the instance's regional volume is mounted; without one the logs stay there.
RUN groupadd --system --gid 65532 redo \
 && useradd --system --uid 65532 --gid 65532 --no-create-home \
      --home-dir /nonexistent --shell /usr/sbin/nologin redo \
 && install -d -o 65532 -g 65532 -m 0700 /var/lib/redo

# This platform's binary, as the gates built it.
ARG TARGETARCH
COPY bin/redo-linux-${TARGETARCH} /usr/local/bin/redo

# The launcher probes plaintext (no HEALTH_CA): the chassis's health_probe_port,
# 8444 by default, which serves only grpc.health.v1, not the TLS port 8443.
COPY --from=launcher /launcher-linux-${TARGETARCH} /usr/local/bin/launcher
ENV LAUNCH_CMD="redo" HEALTH_PORT=8444
USER 65532:65532
ENTRYPOINT ["launcher"]
