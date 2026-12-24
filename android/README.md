# Android (cargo-apk)

Estrutura preparada para build Android do `sysarch-desktop` (egui/eframe).

## Pré-requisitos
- Android NDK/SDK instalado
- `cargo install cargo-apk`
- target: `rustup target add aarch64-linux-android`

## Build
```bash
cd crates/sysarch-desktop
cargo apk build --release --lib
```

O `Cargo.toml` do desktop já inclui metadata `[package.metadata.android]`.
