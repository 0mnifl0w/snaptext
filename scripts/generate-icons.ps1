$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$destination = Join-Path $PSScriptRoot '../src-tauri/icons'
New-Item -ItemType Directory -Force -Path $destination | Out-Null
foreach ($size in 32,128,256) {
    $bitmap = New-Object System.Drawing.Bitmap $size,$size
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.Clear([System.Drawing.Color]::FromArgb(15,23,42))
        $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(56,189,248)),($size/12)
        $graphics.DrawRectangle($pen,($size/5),($size/5),($size*3/5),($size*3/5))
        $pen.Dispose()
        $bitmap.Save((Join-Path $destination ($size.ToString()+'x'+$size+'.png')), [System.Drawing.Imaging.ImageFormat]::Png)
        if ($size -eq 256) {
            $icon = [System.Drawing.Icon]::FromHandle($bitmap.GetHicon())
            $stream = [System.IO.File]::Create((Join-Path $destination 'icon.ico'))
            try { $icon.Save($stream) } finally { $stream.Dispose(); $icon.Dispose() }
        }
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
}
