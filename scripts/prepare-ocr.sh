#!/usr/bin/env bash
set -euo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$root/resources/ocr/bin" "$root/resources/ocr/tessdata"
cp "$(command -v tesseract)" "$root/resources/ocr/bin/tesseract"
for language in rus eng; do
  curl --fail --location --retry 3 "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/$language.traineddata" --output "$root/resources/ocr/tessdata/$language.traineddata"
done
curl --fail --location 'https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/LICENSE' --output "$root/resources/ocr/LICENSE-tessdata.txt"
curl --fail --location 'https://raw.githubusercontent.com/tesseract-ocr/tesseract/5.5.0/LICENSE' --output "$root/resources/ocr/LICENSE-tesseract.txt"
# AppImage packing must also include the runtime's linked libraries.
ldd "$root/resources/ocr/bin/tesseract" | awk '$2 == "=>" && $3 ~ /^\// && $3 !~ /libc\.so|libm\.so|libpthread\.so|libdl\.so|librt\.so/ {print $3}' | while IFS= read -r library; do
  cp -L "$library" "$root/resources/ocr/bin/"
done
mkdir -p "$root/resources/ocr/licenses"
for package in tesseract-ocr libtesseract5 liblept5; do
  if [[ -f "/usr/share/doc/$package/copyright" ]]; then
    cp "/usr/share/doc/$package/copyright" "$root/resources/ocr/licenses/$package.txt"
  fi
done
