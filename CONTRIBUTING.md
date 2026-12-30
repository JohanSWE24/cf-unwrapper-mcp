# Development

Use stable Rust, Git and a native C compiler. Keep Cargo.lock under version control. Reproduce the issue with a small synthetic fixture and test the public stdio interface. Update docs/tools.md from tools/list after any schema change. Run the following before a pull request.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-features
cargo build --release --locked
```

The CF and CFE XML test fixtures come from RunetX/cf-unwrapper (MIT in tests/fixtures/upstream). Demo.epf is generated with cargo run --example fixture. Module.epf is Demo with an exported empty Тест procedure. Include no customer data.

## Publication

Create a new empty repository on GitHub if needed. From the project root run the following, skipping initialization if already committed.

```sh
git init -b main
git add .
git commit -m "Initial cf-unwrapper-mcp preview"
git remote add origin https://github.com/JohanSWE24/cf-unwrapper-mcp.git
git push -u origin main
```

Use Linux and Bash for registry packaging. The upstream crate is a pinned Git dependency. The script prepares a separate tree, includes the MIT engine source and notices, and verifies the package. Run from a clean checkout.

```sh
stage=$(mktemp -d)/crate
bash scripts/prepare-crate.sh "$stage"
cargo publish --manifest-path "$stage/Cargo.toml" --dry-run --allow-dirty
```

After reviewing artifacts, set the CARGO_REGISTRY_TOKEN secret in the crates-io environment and restrict release tags. The following commands trigger the release workflow, including registry publication. Do not also publish manually.

```sh
git tag v0.1.0
git push origin v0.1.0
```
