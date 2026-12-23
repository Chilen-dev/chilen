# Packaging

Everything the Linux release artifacts are built from.

- `stage.sh` is the single source of truth for installed files: it lays out
  `bin/`, `share/applications`, `share/icons`, `share/metainfo` and `share/doc`
  under a prefix that stands in for `/usr`.
- `build-tar.sh`, `build-deb.sh`, `build-rpm.sh` call it and wrap the result as
  tar.xz, .deb and .rpm. They take `<binary> <version> ...` and write into
  `<outdir>`, so CI only has to build the binary and call one of them.
- `linux/` holds the desktop entry and AppStream metainfo, `icons/` the app
  icon, `deb/control.in` and `rpm/chilen.spec` the package metadata.

The app id is `dev.tpaau.Chilen` and appears in every file name plus
`APP_ID` in `src/main.rs`. Renaming it means touching all of those.

Build an artifact locally:

```sh
cargo build --release --features linux
./packaging/build-tar.sh target/release/chilen 1.0.0 x86_64 dist/
./packaging/build-deb.sh target/release/chilen 1.0.0 amd64 dist/
./packaging/build-rpm.sh target/release/chilen 1.0.0 dist/
```

## Flatpak

`flatpak/dev.tpaau.Chilen.yml` is the app manifest. On a tag build,
`release.yml` substitutes `@TAG@` with the tag; a dry run drops the tag line
and builds the default branch. Locally, generate a working copy that builds
your checkout instead:

```sh
sed -e 's|- type: git|- type: dir|' \
    -e 's|url: https://github.com/Chilen-dev/chilen.git|path: ../..|' \
    -e '/tag: "@TAG@"/d' \
    packaging/flatpak/dev.tpaau.Chilen.yml > packaging/flatpak/local.yml
flatpak-builder --user --install --force-clean ~/flatpak-build packaging/flatpak/local.yml
```

Note that running this inside a container causes SELinux labels to get messed up, so you won't be
able to run the installed package on the host. Run the `flatpak-builder` command on the host to
prevent this.

You can also relabel the installation:
```sh
restorecon -RFv ~/.local/share/flatpak/app/dev.tpaau.Chilen
```
