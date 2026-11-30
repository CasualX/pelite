#!/usr/bin/env bash
set -euo pipefail

if (( $# < 3 || $# > 4 )); then
    printf 'Usage: %s MSVC_TOOLS_DIR WINDOWS_SDK_DIR SDK_VERSION [OUTPUT_DIR]\n' "$0" >&2
    exit 2
fi

sample_dir=$(cd -- "$(dirname -- "$0")/.." && pwd)
msvc=$(realpath -- "$1")
sdk=$(realpath -- "$2")
version=$3
output_dir=$(realpath -m -- "${4:-$sample_dir/bin}")
signer_args=()
if [[ -n ${OSSLSIGNCODE:-} ]]; then
    signer_args+=("-DPELITE_OSSLSIGNCODE=$OSSLSIGNCODE")
fi
export WINEDEBUG=${WINEDEBUG:--all}

stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
for arch in x86 x64; do
    build_dir="$sample_dir/target/wine-$arch"
    cmake -S "$sample_dir" -B "$build_dir" -G Ninja \
        "-DCMAKE_TOOLCHAIN_FILE=$sample_dir/build/wine-msvc.cmake" \
        "-DPELITE_MSVC_DIR=$msvc" "-DPELITE_SDK_DIR=$sdk" \
        "-DPELITE_SDK_VERSION=$version" "-DPELITE_ARCH=$arch" \
        -DCMAKE_BUILD_TYPE=Release -DPELITE_SAMPLE_SIGN=ON "${signer_args[@]}"
    cmake --build "$build_dir" --target native_fixture
    cmake --install "$build_dir" --component Native --prefix "$stage"
done

mkdir -p -- "$output_dir"
install -m 0644 "$stage/bin/"{sample,sample64}.dll "$output_dir/"
