# Store Counter

A backend that keeps data of its own with `arrumo:plugin/store`. Its manifest declares
`code.backend.sandbox.store`, which needs manifest schema 20.

Build the component and the package:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/store_counter.wasm -o counter.wasm
python ../../tools/package_plugin.py --include counter.wasm . store-counter.zip
```

Then install the ZIP, turn the plugin on in Settings, and call it twice for a workspace:

```sh
arrumo-workspaces install-plugin-zip store-counter.zip
echo '{"name": "intro"}' | arrumo-workspaces invoke-plugin store-counter 1
```

The second call answers `{"name":"intro","count":2}`.
