# Local development builds, and `just gates`: the checks the build job and the
# looper's lands run on every change to main (README: Building).

TACPLUS := env_var_or_default("TACPLUS_BIN", "tacplus")

default: generate

# Regenerate target/generated-sources (not committed: redo-model and the chassis
# crates Cargo.toml names by path) with exactly the release tacplus.lock pins
# (moved only by `tacplus pin`, in a commit); any other compiler is refused, so a
# new patch never reaches main without a commit. Generated code is never
# committed or edited by hand, so generation must leave every tracked file as it
# found it. The build job keeps what this writes for its security checks, so
# clippy and cargo-deny see the generated crates too.
generate:
  #!/usr/bin/env bash
  set -euo pipefail
  # The pin is an exact release (X.Y.Z) or main at a commit (`tacplus: main`,
  # `commit: <40 hex>`; the release cycle's rule 5), which the build image's
  # tacplus builds from source and stamps main-<12 hex> (tacplus images/tacplus.sh).
  pin="$(sed -n -E 's/^tacplus:[[:space:]]*"?([0-9]+\.[0-9]+\.[0-9]+|main)"?[[:space:]]*$/\1/p' tacplus.lock)"
  [[ -n "$pin" ]] || { echo "generate: tacplus.lock pins no tacplus release (X.Y.Z, or main with commit:)" >&2; exit 1; }
  if [[ "$pin" == main ]]; then
    commit="$(sed -n -E 's/^commit:[[:space:]]*"?([0-9a-f]{40})"?[[:space:]]*$/\1/p' tacplus.lock)"
    [[ -n "$commit" ]] || { echo "generate: tacplus.lock pins main without commit: <40 hex>" >&2; exit 1; }
    pin="main-${commit:0:12}"
  fi
  running="$({{TACPLUS}} --version | awk '{print $NF}')"
  running="${running#v}"
  if [[ "$running" != "$pin" ]]; then
    echo "generate: tacplus.lock pins tacplus $pin, but {{TACPLUS}} is $running" >&2; exit 1
  fi
  before="$(git status --porcelain --untracked-files=no; git diff HEAD | sha256sum)"
  {{TACPLUS}} build --tag latest
  if [[ "$(git status --porcelain --untracked-files=no; git diff HEAD | sha256sum)" != "$before" ]]; then
    echo "generate: tacplus build changed tracked files:" >&2; git status --short >&2; exit 1
  fi

# Nothing under a build output may be tracked.
check-generated: generate
  test -z "$(git ls-files target)" || { echo "check-generated: target/ is build output and must not be committed" >&2; exit 1; }
  test -z "$(git ls-files bin)" || { echo "check-generated: bin/ is build output and must not be committed" >&2; exit 1; }

# Cargo.lock is committed and never moved by a build (--locked); protoc must be
# on the path (a dependency's build script runs it).
build: generate
  cargo build --all-targets --locked

test: build
  cargo test --locked

# The binary the image ships, one per platform it is built for: the release
# pipeline builds linux/amd64 and linux/arm64 in one `docker buildx build` from
# what the gates built, so the gates cross-build both (static musl, with
# cargo-zigbuild and zig, which tacplus.lock's build image carries; the flags
# of the fleet gateway's `rust:` client recipe, tacplus#195) and put each where
# the Dockerfile COPYs it by TARGETARCH: bin/redo-linux-<arch>, untracked.
release-binaries: generate
  #!/usr/bin/env bash
  set -euo pipefail
  mkdir -p bin
  for pair in amd64=x86_64-unknown-linux-musl arm64=aarch64-unknown-linux-musl; do
    arch="${pair%%=*}" triple="${pair#*=}"
    cargo zigbuild --release --locked --target "$triple"
    cp "target/$triple/release/redo" "bin/redo-linux-$arch"
  done

# The gates every change passes before it is pushed: generate first, so the
# build and the tests compile what the pinned tacplus writes, never stale code;
# then the image's binaries.
gates: check-generated test release-binaries

clean:
  rm -rf target bin
