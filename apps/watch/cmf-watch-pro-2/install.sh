#!/bin/sh
set -eu

elf="$1"
name="${elf##*/}"
package="$elf.wp2app"
version="${CARGO_PKG_VERSION:-0.1.0}"

log() {
    case "$1" in
        info)  rgb='150;200;232'; face=':3' ;;
        ok)    rgb='120;222;132'; face='^_^' ;;
        error) rgb='235;78;78';   face='x_x' ;;
    esac
    if [ -t 1 ] && [ "${TERM:-}" != dumb ] && [ -z "${NO_COLOR:-}" ]; then
        printf '\033[38;2;150;150;158m[%s\033[38;2;197;155;179m/\033[38;2;244;160;200m5]\033[0m ' "$stage"
        printf '\033[38;2;%sm[%s] %s %s\033[0m\n' "$rgb" "$1" "$2" "$face"
    else
        printf '[%s/5] [%s] %s %s\n' "$stage" "$1" "$2" "$face"
    fi
}

step() { stage=$1; log info "$2"; }
wp2apps() {
    uv run --quiet --project "$sdk" wp2apps "$@" || {
        status=$?
        log error "$1 failed" >&2
        return "$status"
    }
}

step 1 "check elf relocations"
sysroot="$(rustc --print sysroot)"
rust_info="$(rustc -vV)"
host="$(printf '%s\n' "$rust_info" | sed -n 's/^host: //p')"
tools="$sysroot/lib/rustlib/$host/bin"
relocations="$("$tools/llvm-readobj" -r "$elf")"
if printf '%s\n' "$relocations" | grep -Eq 'MOVW|MOVT'; then
    log error "unsupported MOVW/MOVT relocations (build with --release)" >&2
    exit 1
fi

step 2 "sync watch sdk"
sdk="$(cd "$(dirname "$0")/../../../.sdk/cmf-watch-sdk" && pwd)"
if ! command -v uv >/dev/null; then
    log error "missing uv (brew install uv)" >&2
    exit 1
fi
uv sync --quiet --project "$sdk"

step 3 "pack $name v$version"
IFS=. read -r major minor patch <<EOF
$version
EOF
"$tools/llvm-objcopy" -O binary --set-section-flags .data=alloc,load,contents "$elf" "$elf.bin"
rm -f "$package"
wp2apps pack "$elf.bin" --elf "$elf" --name "$name" \
    --version "$((major << 20 | minor << 10 | patch))" --output "$package"

watch="${WATCH:-}"
if [ -n "$watch" ]; then
    step 4 "use $watch"
else
    step 4 "scan for watches (turn off bluetooth on your phone)"
    devices="$(wp2apps scan --show-address)"
    watch="$(printf '%s\n' "$devices" | grep -o '"address": "[^"]*"' | cut -d'"' -f4)"
    case "$(printf '%s\n' "$watch" | grep -c .)" in
        1) log ok "found $watch" ;;
        0)
            log error "no watch found (check bluetooth permissions for RustRover)" >&2
            exit 1
            ;;
        *)
            log error "multiple watches found (set WATCH to one of these addresses)" >&2
            printf '%s\n' "$watch" >&2
            exit 1
            ;;
    esac
fi

step 5 "install over bluetooth"
result="$(wp2apps install "$package" --address "$watch")"
slot="$(printf '%s\n' "$result" | sed -n 's/^{"installed": "\([^"]*\)"}$/\1/p')"
log ok "installed $name${slot:+ · slot $slot}"
