#!/usr/bin/env bash
# Build a release tree without unpublished Git dependencies. Run from repo root.
set -euo pipefail
dst=${1:?pass a new output directory outside this repository}
mkdir "$dst"
cp -R Cargo.toml Cargo.lock README*.md LICENSE CHANGELOG.md CONTRIBUTING.md SECURITY.md src examples tests docs "$dst/"
revision=$(sed -n 's/^cf-unwrapper = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
test "${#revision}" = 40
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git -C "$work" init -q
git -C "$work" fetch -q --depth=1 https://github.com/RunetX/cf-unwrapper "$revision"
git -C "$work" checkout -q FETCH_HEAD
core="$work/crates/cf-unwrapper"
cd "$dst"
# Keep documentation links usable when crates.io renders the README.
sed -Ei 's@\]\((docs/|examples/|README|LICENSE|CONTRIBUTING|SECURITY|CHANGELOG)@](https://github.com/JohanSWE24/cf-unwrapper-mcp/blob/main/\1@g' README*.md
sed -i 's/До появления версии в реестре используйте GitHub./Пакет включает исходный код ядра cf-unwrapper./;s/ после публикации версии 0.1.0//' README.md
sed -i 's/Until the first registry release is available, install from GitHub./The package includes the cf-unwrapper source./;s/ once 0.1.0 is published//' README.en.md
mkdir engine
cp -R "$core"/{src,formats,licenses,LICENSE} engine/
printf '%s\n' "RunetX/cf-unwrapper $revision" > engine/ORIGIN
sed -i '/^cf-unwrapper = /d' Cargo.toml
sed -n '/^\[dependencies\]/,$p' "$core/Cargo.toml" | grep -vE '^\[|^serde_json' > engine-deps
sed -i '/^\[dependencies\]/r engine-deps' Cargo.toml
rm engine-deps
cat >>src/lib.rs <<'RUST'

#[path = "../engine/src/lib.rs"]
#[doc(hidden)]
pub mod engine;
pub use engine::*;
extern crate self as cf_unwrapper;
RUST
sed -i 's/cf_unwrapper::/cf_unwrapper_mcp::/g' tests/integration.rs examples/fixture.rs
cargo package --allow-dirty
