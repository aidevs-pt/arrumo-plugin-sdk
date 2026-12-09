# Prime Table

A backend that keeps files of its own. Its manifest declares `code.backend.sandbox.files`,
which needs manifest schema 21, and `limits.scratchMiB` for what the folder may keep.

The backend is built for WASI 0.2, so the file calls are the ordinary ones (`std::fs` in
Rust) and the plugin's folder is the current folder. Nothing else of the computer is
reachable: no path out of the folder, no environment, no network.

Build the component and the package. This target makes a component by itself, so there is
no `wasm-tools` step:

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/prime_table.wasm primes.wasm
python ../../tools/package_plugin.py --include primes.wasm . prime-table.zip
```

Then install the ZIP, turn the plugin on in Settings, and call it twice for a workspace:

```sh
arrumo-workspaces install-plugin-zip prime-table.zip
echo '{"n": 100}' | arrumo-workspaces invoke-plugin prime-table 1
```

The first call answers `{"built":true,"n":100,"prime":541}` and the second `"built":false`.

## What to expect of the folder

- One folder for each workspace, and one for calls made for the whole app.
- It is a cache. A call that takes it over its size, or over 4,096 files and folders, is
  stopped and **the whole folder is emptied**. So handle one case: a file is missing, make
  it again. What must last belongs in the [store](../store).
- Count on 16 files in use at a time. Close what you no longer need.
- It is removed with the plugin, and kept while the plugin is off.
