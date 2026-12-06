param([string]$TesseractDirectory = 'C:\Program Files\Tesseract-OCR')
$ErrorActionPreference = 'Stop'
$destination = Join-Path $PSScriptRoot '../resources/ocr'
if (-not (Test-Path (Join-Path $TesseractDirectory 'tesseract.exe'))) { throw 'Install Tesseract first or pass -TesseractDirectory.' }
New-Item -ItemType Directory -Force -Path $destination | Out-Null
Get-ChildItem -LiteralPath $TesseractDirectory -File | Where-Object { $_.Extension -in '.dll','.txt','.md' -or $_.Name -eq 'tesseract.exe' -or $_.Name -match 'LICENSE|COPYING|NOTICE' } | Copy-Item -Destination $destination
if (Test-Path (Join-Path $TesseractDirectory 'doc')) {
    Copy-Item -LiteralPath (Join-Path $TesseractDirectory 'doc') -Destination (Join-Path $destination 'upstream-doc') -Recurse -Force
}
$models = Join-Path $destination 'tessdata'
New-Item -ItemType Directory -Force -Path $models | Out-Null
$revision = '4.1.0'
foreach ($language in 'rus','eng') {
    Invoke-WebRequest "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/$revision/$language.traineddata" -OutFile (Join-Path $models "$language.traineddata")
}
Invoke-WebRequest "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/$revision/LICENSE" -OutFile (Join-Path $destination 'LICENSE-tessdata.txt')
Invoke-WebRequest 'https://raw.githubusercontent.com/tesseract-ocr/tesseract/5.5.0/LICENSE' -OutFile (Join-Path $destination 'LICENSE-tesseract.txt')
& (Join-Path $destination 'tesseract.exe') --version
if ($LASTEXITCODE -ne 0) { throw 'Packaged Tesseract runtime failed.' }
