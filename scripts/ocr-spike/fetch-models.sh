#!/usr/bin/env bash
set -euo pipefail
: "${TESSDATA_DIR:?TESSDATA_DIR is required}"
mkdir -p "$TESSDATA_DIR"
commit=87416418657359cb625c412a48b6e1d6d41c29bd
for item in \
  'fas db1c0a91208aff00d3cf1ed2c1d23f76419afd5f024688b4f71adc3f2ce4a505' \
  'eng 7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2'; do
  set -- $item
  curl -fL --retry 3 "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/$commit/$1.traineddata" -o "$TESSDATA_DIR/$1.traineddata"
  echo "$2  $TESSDATA_DIR/$1.traineddata" | sha256sum --check
 done
