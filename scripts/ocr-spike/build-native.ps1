$ErrorActionPreference = 'Stop'
if (-not $env:PREFIX) { throw 'PREFIX is required' }
$work = Join-Path $env:RUNNER_TEMP 'ocr-spike-native'
New-Item -ItemType Directory -Force -Path $work, $env:PREFIX | Out-Null
function Fetch($url, $out, $sha) {
  Invoke-WebRequest -Uri $url -OutFile $out
  if ((Get-FileHash $out -Algorithm SHA256).Hash.ToLower() -ne $sha) { throw "SHA-256 mismatch for $out" }
}
$lept = Join-Path $work 'leptonica-1.86.0.tar.gz'
$tess = Join-Path $work 'tesseract-5.5.4.tar.gz'
Fetch 'https://github.com/DanBloomberg/leptonica/archive/refs/tags/1.86.0.tar.gz' $lept 'b4447faf61a8786a9b211d58d4103d85d47fd3a5dd418d5a6bc525d41db54ccc'
Fetch 'https://github.com/tesseract-ocr/tesseract/archive/refs/tags/5.5.4.tar.gz' $tess 'a8dbf8b8c8ee427ff6ad1d99116502feaf59440af1adb893caf60a6576826cf4'
Remove-Item -Recurse -Force -ErrorAction SilentlyContinue (Join-Path $work 'leptonica-1.86.0'), (Join-Path $work 'tesseract-5.5.4')
tar -xzf $lept -C $work
tar -xzf $tess -C $work
$leptPrefix = Join-Path $env:PREFIX 'leptonica'; $tessPrefix = Join-Path $env:PREFIX 'tesseract'
cmake -S (Join-Path $work 'leptonica-1.86.0') -B (Join-Path $work 'leptonica-build') -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DENABLE_ZLIB=OFF -DENABLE_PNG=OFF -DENABLE_JPEG=OFF -DENABLE_TIFF=OFF -DENABLE_WEBP=OFF -DENABLE_OPENJPEG=OFF -DENABLE_GIF=OFF -DSW_BUILD=OFF "-DCMAKE_INSTALL_PREFIX=$leptPrefix" -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded
cmake --build (Join-Path $work 'leptonica-build') --parallel
cmake --install (Join-Path $work 'leptonica-build')
cmake -S (Join-Path $work 'tesseract-5.5.4') -B (Join-Path $work 'tesseract-build') -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TRAINING_TOOLS=OFF -DBUILD_TESTS=OFF -DDISABLE_CURL=ON -DDISABLE_ARCHIVE=ON -DDISABLE_TIFF=ON -DINSTALL_CONFIGS=OFF -DGRAPHICS_DISABLED=ON -DDISABLED_LEGACY_ENGINE=OFF -DOPENMP_BUILD=OFF "-DCMAKE_PREFIX_PATH=$leptPrefix" "-DLeptonica_DIR=$leptPrefix" "-DCMAKE_INSTALL_PREFIX=$tessPrefix" -DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded
cmake --build (Join-Path $work 'tesseract-build') --parallel
cmake --install (Join-Path $work 'tesseract-build')
@("Tesseract source 5.5.4 commit c5065e4c17df16a75960a0e0fa50e4399df1ac74", "Leptonica source 1.86.0 commit dbb48b0fd0e10e943ecd9bab7439701842894733") | Set-Content (Join-Path $env:PREFIX 'versions.txt')
