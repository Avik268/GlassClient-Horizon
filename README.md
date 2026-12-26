# GlassClient for Horizon 26.3 (`.hmod`)

Rust port scaffold of **GlassClient** (Alpine midnight-indigo theme + core HUD & utility modules) structured for the official **Horizon 26.3** `.hmod` format (WebAssembly sandboxed mod for **Horizon-Android** & Desktop).

> Note: Horizon runs Minecraft 26.3 in Rust (no Java/JVM). Fabric `.jar` mods do not run in Horizon—`.hmod` packages use Rust + `horizon-mod-api` compiled to `mod.wasm` (for Android/Desktop) or native.

## Build into `glassclient.hmod`

Requires **Rust 1.90+** and `cargo-horizon-mod` (build on a PC or Termux with Rust installed):

```bash
# 1. Install Horizon's mod CLI (pinned to the same Horizon build as your client)
cargo install --locked --git https://github.com/horizon-rust/horizon --rev f1bb66f353cf67f2aa4665293fc75c8d91186fc7 cargo-horizon-mod

# 2. Add the WebAssembly target (required for Horizon-Android sandboxed .hmod)
rustup target add wasm32-unknown-unknown

# 3. Fetch & verify the signed Horizon SDK into .horizon/sdk/
cargo horizon-mod check

# 4. Pack the sandboxed WebAssembly mod into target/horizon-mod/glassclient.hmod
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/glassclient.hmod
```

## Install on Horizon-Android / Desktop

1. Copy `target/horizon-mod/glassclient.hmod` into your Horizon instance's `horizon-mods/` folder.
2. Enable it in `horizon-mods.txt` (beside `options.txt`):
   ```text
   mod.glassclient:true
   ```
   *(Or enable it from Horizon's Mods screen.)*

## Wiring `#[mod_api::horizon_mod] Hooks`

Once `.horizon/sdk/` is fetched by `cargo horizon-mod check`, wire `GlassClientState` in `src/lib.rs` to your pinned SDK's `Hooks` impl (e.g., HUD draw / tick / chat command hooks) and rebuild with `cargo horizon-mod build --wasm`.
