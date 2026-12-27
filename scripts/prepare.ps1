$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$dest = 'rust/assets/bin'
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($line in Get-Content docs/BINARIES.sha256) {
    $expected, $name = $line -split '  '
    $file = "research/extracted/bin/$name"
    if ((Get-FileHash -LiteralPath $file).Hash -ne $expected) { throw "Wrong hash $name" }
    $source = [IO.File]::OpenRead((Resolve-Path $file))
    try {
        $target = [IO.File]::Create((Join-Path $pwd "$dest/$name.gz"))
        try {
            $gz = [IO.Compression.GZipStream]::new($target,[IO.Compression.CompressionLevel]::Optimal)
            try { $source.CopyTo($gz) } finally { $gz.Dispose() }
        } finally { $target.Dispose() }
    } finally { $source.Dispose() }
}

