$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$fixtureDirectory = Join-Path $PSScriptRoot '../crates/snaptext-core/tests/fixtures'
New-Item -ItemType Directory -Force -Path $fixtureDirectory | Out-Null
$bitmap = New-Object System.Drawing.Bitmap 1200,300
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$font = New-Object System.Drawing.Font 'Arial',40
try {
    $graphics.Clear([System.Drawing.Color]::White)
    $graphics.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $russian = -join ([char[]](0x041F,0x0440,0x0438,0x0432,0x0435,0x0442,0x0020,0x043C,0x0438,0x0440))
    $graphics.DrawString(($russian + ' 2026'), $font, [System.Drawing.Brushes]::Black, 40, 35)
    $graphics.DrawString('Hello world 2026', $font, [System.Drawing.Brushes]::Black, 40, 145)
    $bitmap.Save((Join-Path $fixtureDirectory 'bilingual.png'), [System.Drawing.Imaging.ImageFormat]::Png)
} finally {
    $font.Dispose()
    $graphics.Dispose()
    $bitmap.Dispose()
}
