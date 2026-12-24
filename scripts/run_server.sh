#!/usr/bin/env bash
set -euo pipefail
export SYSARCHX_PORT="${SYSARCHX_PORT:-8096}"
export SYSARCHX_GITEA_TOKEN="${SYSARCHX_GITEA_TOKEN:-76f565050a74b3709665afc1df13ca854f4242d7}"
export SYSARCHX_YTMUSIC_HISTORY="${SYSARCHX_YTMUSIC_HISTORY:-$HOME/.local/share/sysarchx/ytmusic_history.json}"
exec "$(dirname "$0")/../target/release/sysarch-server"
