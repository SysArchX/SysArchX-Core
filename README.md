# SysArchX-Core

Sistema pessoal local/VPS em Rust puro (workspace):

- `crates/sysarch-core`: modelos, SQLite, temas, XP/streak.
- `crates/sysarch-server`: backend Axum na VPS (API local, proxy Gitea, ingest de música).
- `crates/sysarch-desktop`: app nativo eframe/egui (Linux desktop; estrutura pronta para Android).

## Build

```bash
source ~/.cargo/env
cargo build --release -p sysarch-server -p sysarch-desktop
```

## Servidor

```bash
export SYSARCHX_GITEA_TOKEN="<token>"
export SYSARCHX_PORT=8095
./target/release/sysarch-server
```

## Coletor YouTube Music (OAuth oficial, sem cookies)

```bash
python3 scripts/ytmusic_collector.py auth   # autoriza no google.com/device uma vez
python3 scripts/ytmusic_collector.py run    # loop de coleta (grava JSON e posta no servidor)
```

## Gitea

Gitea instalado em `/home/lazaro/gitea` (porta 3000) com serviço systemd `gitea`.
