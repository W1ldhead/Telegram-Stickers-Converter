$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
if (!(Test-Path rust/assets/bin/ffmpeg.exe.gz)) { & ./scripts/prepare.ps1 }
Set-Location rust
function Invoke-CargoCheck {
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "Cargo failed: $args" }
}
Invoke-CargoCheck fmt --check
Invoke-CargoCheck clippy --locked --all-targets '--' -D warnings
Invoke-CargoCheck test --locked
Invoke-CargoCheck build --locked --release
Set-Location ..
New-Item -ItemType Directory -Force dist/licenses | Out-Null
Copy-Item rust/target/release/StickerMaker.exe dist/StickerMaker.exe
Copy-Item LICENSE dist/licenses/StickerMaker.txt
Copy-Item research/extracted/licenses/FFmpeg-LGPL.txt dist/licenses/
Copy-Item docs/GPL-3.0.txt dist/licenses/
Copy-Item docs/FFmpeg.txt dist/licenses/
python scripts/notices.py
if ($LASTEXITCODE -ne 0) { throw 'License inventory failed' }
Get-FileHash dist/StickerMaker.exe


