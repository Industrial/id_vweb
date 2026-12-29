# id_vweb


## Use

```sh
vweb            # hello, world
vweb ada        # hello, ada
vweb --version
```

With Nix: `nix run github:Industrial/id_vweb`. With cargo: `cargo install id_vweb`.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
