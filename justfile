set default-list := true
doc_features := "debug,user_properties,physics,avian,rapier"

# Control simultaneous linking operations when building
jobs_arg := if env("BUILD_NJOBS", "0") != "0" {
    "--jobs $BUILD_NJOBS"
} else {
    ""
}

# Comment out this if not using rust nightly
export RUSTFLAGS := "-Dwarnings -Zshare-generics=y -Zthreads=0 -C debuginfo=line-tables-only"
export RUSTDOCFLAGS := "-Dwarnings -Zshare-generics=y -Zthreads=0 -C debuginfo=line-tables-only"

#### High-level checks jobs

check: clippy fmt build

check-ci: check doc-test build-all test test-no-render doc-build book-build

check-all: check-ci check-all-features

check-release: check-all
    cargo publish --dry-run

#### Low-level checks jobs

clippy:
    cargo clippy --workspace --all-targets --all-features -- --deny warnings

fmt:
    cargo fmt --all -- --check

test: build-tests
    cargo test {{ jobs_arg }} --workspace --all-features

test-no-render:
    cargo test {{ jobs_arg }} --workspace --no-default-features --lib
    cargo test {{ jobs_arg }} --workspace --no-default-features --features atlas --lib

#### Build jobs

build: build-lib

build-all: build-lib build-tests build-examples

build-lib:
    cargo build --workspace --all-features --lib

build-examples: build-lib
    cargo build {{ jobs_arg }} --workspace --all-features --examples

build-tests: build-lib
    cargo build {{ jobs_arg }} --workspace --all-features --tests
check-all-features:
    cargo check-all-features

#### Documentation jobs

doc-test:
    cargo test --workspace --doc --all-features

doc-build:
    cargo doc --features={{ doc_features }}

book-build:
    mdbook --version &>/dev/null && (cd ./book && mdbook build)

book-serve:
    mdbook --version &>/dev/null && (cd ./book && mdbook serve)

book-prepare-env:
    cargo install mdbook
    cargo install mdbook-mermaid

#### Showcase jobs

# Record a single showcase scene (e.g. `just showcase-scene physics`)
showcase-scene scene:
    tools/showcase/record.sh {{ scene }}

# Regenerate every showcase GIF in media/
showcase:
    tools/showcase/record.sh physics
    tools/showcase/record.sh world_streaming
    for part in orthogonal isometric hexagonal; do SHOWCASE_NO_GIF=1 tools/showcase/record.sh orientation_$part; done
    tools/showcase/make_gif.sh target/showcase/orientation_orthogonal:target/showcase/orientation_isometric:target/showcase/orientation_hexagonal media/showcase_orientations.gif 20 640 60
    tools/showcase/hot_reload.sh

# Regenerate the hot-reload showcase GIF (Tiled recording next to the game)
showcase-hot-reload:
    tools/showcase/hot_reload.sh
