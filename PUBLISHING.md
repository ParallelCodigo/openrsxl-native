# Publishing under ParallelCodigo

Prerequisites: Rust stable, Cargo, Git and GitHub CLI, authenticated to your own accounts. Confirm the package name is available before creating a public release. The alternate name was selected to distinguish it from an unrelated PyPI package named openrsxl; crates.io availability has not been confirmed.

```sh
cargo test --all-targets
cargo package
# Confirm the GitHub account, then create the public repository:
gh auth login
gh auth status
git init -b main
git add .
git commit -m 'Initial experimental native Rust spreadsheet API'
gh repo create ParallelCodigo/openrsxl-native --public --source=. --remote=origin --push
# Add repository = "https://github.com/ParallelCodigo/openrsxl-native" to Cargo.toml
# after repository creation; commit and push that change.
# Confirm package availability and run preflight:
cargo search openrsxl-native --limit 10
cargo login
cargo publish --dry-run
# Only after tests, packaging and review succeed:
cargo publish
```

If a step fails, stop and resolve it before continuing. Do not paste tokens into chat, commit credentials, or publish a broken build. No GitHub repository or crates.io publication was created by the authoring session.
