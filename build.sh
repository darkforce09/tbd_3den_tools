#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$repo_root"

for tool in x86_64-w64-mingw32-gcc x86_64-w64-mingw32-ar; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Missing required MinGW-w64 tool: $tool" >&2
        exit 1
    fi
done

hemtt_bin="${HEMTT:-}"
if [[ -z "$hemtt_bin" ]]; then
    if command -v hemtt >/dev/null 2>&1; then
        hemtt_bin="$(command -v hemtt)"
    elif [[ -x "$HOME/.local/bin/hemtt" ]]; then
        hemtt_bin="$HOME/.local/bin/hemtt"
    else
        echo "Missing required build tool: hemtt" >&2
        exit 1
    fi
fi

CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar \
cargo build --release --locked -p tbd_extension -p tbd_mcp_bridge --target x86_64-pc-windows-gnu

cp "target/x86_64-pc-windows-gnu/release/tbd_3den_tools_x64.dll" "tbd_3den_tools_x64.dll"
cp "target/x86_64-pc-windows-gnu/release/tbd_mcp.exe" "tbd_mcp.exe"

cargo build --release --locked -p tbd_mcp_bridge
cp "target/release/tbd_mcp" "tbd_mcp"

"$hemtt_bin" build

echo "Complete mod: $repo_root/.hemttout/build (plus native Linux MCP client: $repo_root/tbd_mcp)"
