## Use of generative AI
See the [AI Usage Policy](https://github.com/tpaau/chilen/blob/main/AI_POLICY.md).


## Modules

Project modules are managed in a
[Cargo workspace](https://doc.rust-lang.org/book/ch14-03-cargo-workspaces.html).


### Building
You will need to have Rust installed on your system to compile this program. Any toolchain will do.

All platforms need you to have `cmake` installed on your system.

On Linux, you will also need the development files for `alsa-lib`. They
usually can be installed as `alsa-lib-devel`.

On Windows, you need:
- Rust via [rustup](https://rustup.rs/) — the default MSVC toolchain
- The Visual Studio Build Tools with the *Desktop development with C++* workload,
  which provides the linker
- [CMake](https://cmake.org/), needed to build the bundled libopus

The GNU toolchain (`rustup default stable-x86_64-pc-windows-gnu`) also works,
given a MinGW environment that provides `mingw32-make`.

Consider installing [`just`](https://github.com/casey/just) for running some of
the development commands. This is entirely optional, though.

### Running
Start the app:
```bash
cargo run
```

You might also want to pass the `-l trace` flag for more debug info:
```bash
cargo run -- -l trace
```

> [!TIP]
> You can override the music, cache, and data directories from the CLI, with the `dev-opts` feature enabled.

## Checks

Check your changes locally before opening a PR. You can run `just check` anywhere in the repo to run the series of commands verifying the format of the code, running tests, and checking dependencies. Note that you will need [`cargo-deny`](https://github.com/embarkstudios/cargo-deny) to perform a full check. If you don't want to install Just, you can also copy the commands from the `justfile` and run them manually.
