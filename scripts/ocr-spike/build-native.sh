#!/usr/bin/env bash
set -euo pipefail
: "${PREFIX:?PREFIX is required}"
work="${RUNNER_TEMP:-/tmp}/ocr-spike-native"
mkdir -p "$work" "$PREFIX"
fetch() { local url="$1" out="$2" sha="$3"; curl -fL --retry 3 --retry-delay 2 "$url" -o "$out"; echo "$sha  $out" | sha256sum --check; }
lept_tar="$work/leptonica-1.86.0.tar.gz"
tess_tar="$work/tesseract-5.5.4.tar.gz"
fetch https://github.com/DanBloomberg/leptonica/archive/refs/tags/1.86.0.tar.gz "$lept_tar" b4447faf61a8786a9b211d58d4103d85d47fd3a5dd418d5a6bc525d41db54ccc
fetch https://github.com/tesseract-ocr/tesseract/archive/refs/tags/5.5.4.tar.gz "$tess_tar" a8dbf8b8c8ee427ff6ad1d99116502feaf59440af1adb893caf60a6576826cf4
rm -rf "$work/leptonica-1.86.0" "$work/tesseract-5.5.4"
tar -xzf "$lept_tar" -C "$work"
tar -xzf "$tess_tar" -C "$work"
cmake -S "$work/leptonica-1.86.0" -B "$work/leptonica-build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DENABLE_ZLIB=OFF -DENABLE_PNG=OFF -DENABLE_JPEG=OFF -DENABLE_TIFF=OFF -DENABLE_WEBP=OFF -DENABLE_OPENJPEG=OFF -DENABLE_GIF=OFF -DSW_BUILD=OFF -DCMAKE_INSTALL_PREFIX="$PREFIX/leptonica"
cmake --build "$work/leptonica-build" --parallel
cmake --install "$work/leptonica-build"
cmake -S "$work/tesseract-5.5.4" -B "$work/tesseract-build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TRAINING_TOOLS=OFF -DBUILD_TESTS=OFF -DDISABLE_CURL=ON -DDISABLE_ARCHIVE=ON -DDISABLE_TIFF=ON -DINSTALL_CONFIGS=OFF -DGRAPHICS_DISABLED=ON -DDISABLED_LEGACY_ENGINE=OFF -DOPENMP_BUILD=OFF -DCMAKE_PREFIX_PATH="$PREFIX/leptonica" -DLeptonica_DIR="$PREFIX/leptonica" -DCMAKE_INSTALL_PREFIX="$PREFIX/tesseract"
cmake --build "$work/tesseract-build" --parallel
cmake --install "$work/tesseract-build"
cat > "$PREFIX/versions.txt" <<EOF
Tesseract source 5.5.4 commit c5065e4c17df16a75960a0e0fa50e4399df1ac74
tesseract source sha256 a8dbf8b8c8ee427ff6ad1d99116502feaf59440af1adb893caf60a6576826cf4
Leptonica source 1.86.0 commit dbb48b0fd0e10e943ecd9bab7439701842894733
Leptonica source sha256 b4447faf61a8786a9b211d58d4103d85d47fd3a5dd418d5a6bc525d41db54ccc
EOF
