# id_vtemplate

<!-- template:start -->
The template for `id_v*` repositories: one small tool per repository, written in
[Voltaic](https://crates.io/crates/voltaic-driver) on
[id_effect](https://crates.io/crates/id_effect), with a flake, a devenv, CI, a
coverage gate and a release workflow that publishes to GitHub and crates.io.
[equilibrium](https://github.com/Industrial/equilibrium) keeps every `id_v*`
repository on the others' latest releases.

## A new tool from the template

```sh
export GH_TOKEN=$(gh auth token --user Industrial)
gh repo create Industrial/id_vfoo --template Industrial/id_vtemplate --public --clone
cd id_vfoo
bin/rename vfoo "What vfoo does, in one sentence"   # id_vtemplate/vtemplate -> id_vfoo/vfoo
devenv test && devenv shell -- coverage             # green before the first push
git commit -am "feat: id_vfoo from the id_v* template" && git push
bin/onboard Industrial/id_vfoo                      # settings, topic, the main ruleset
cd ~/.dotfiles && bin/with-devenv bin/secret-to-github crates-io-token CARGO_REGISTRY_TOKEN Industrial/id_vfoo
```

Then replace the greeting with the tool, keeping the shape: pure decisions in
their own `.vlt` files, every effect behind a capability in `ports.vlt`, the real
capabilities only in `live.vlt`, and the program tested on in-memory ones. Add the
repository to `features.nix.equilibrium.repos` in nixos-dotfiles, and tag `v0.1.0`
once CI on main is green.

A template carries files only: GitHub settings, rulesets and secrets are not
copied, which is what `bin/onboard` (idempotent) and the secret step are for.

## What is in it

| Path | What |
|------|------|
| `src/cli.vlt` | Pure: the command line |
| `src/ports.vlt` | The capabilities: stdout, stderr, the exit status |
| `src/app.vlt` | The program over the capabilities, tested on in-memory ones |
| `src/live.vlt` | The real capabilities and the entry point; the only file that touches the machine |
| `src/lib.rs`, `src/main.rs`, `tests/suite.rs` | `include!`s of the generated Rust, and the entry point |
| `tests/vlt/cli.vlt` | The binary itself, run by the tests |
| `build.rs` | Compiles `src/*.vlt` and `tests/vlt/*.vlt` with Voltaic as a library |
| `coverage.toml` | `min = 95`: the coverage gate; it only rises, nothing may be excluded |
| `flake.nix`, `nix/package.nix` | Package (from `Cargo.lock` alone), overlay, checks; the `id_vcov` input for coverage |
| `devenv.nix` | `check`, `check-nix`, `coverage`; `devenv test` is the CI gate |
| `.github/workflows/ci.yml` | devenv, flake, reproduce, gitleaks, coverage |
| `.github/workflows/publish.yml` | Tag `vX.Y.Z`: version check, GitHub Release, binary + .crate + SBOM + provenance, crates.io |
| `.github/rulesets/main.json` | The `main` ruleset `bin/onboard` applies |
| `bin/onboard`, `bin/rename` | Repository settings; turning the template into your tool |
<!-- template:end -->

## Use

```sh
vtemplate            # hello, world
vtemplate ada        # hello, ada
vtemplate --version
```

With Nix: `nix run github:Industrial/id_vtemplate`. With cargo: `cargo install id_vtemplate`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
