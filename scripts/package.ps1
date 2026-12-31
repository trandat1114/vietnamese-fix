# Tests, builds and packs target\installer\VietnameseFix-<version>-setup.exe.
# Needs Inno Setup 6: winget install JRSoftware.InnoSetup
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 is not installed: winget install JRSoftware.InnoSetup' }
$version = [regex]::Match((Get-Content "$root\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value

Push-Location $root
try {
    cargo test --locked
    if ($LASTEXITCODE) { throw 'tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'build failed' }
    & $iscc /Qp "/DVersion=$version" installer\setup.iss
    if ($LASTEXITCODE) { throw 'packing failed' }
    Get-Item "target\installer\VietnameseFix-$version-setup.exe"
}
finally {
    Pop-Location
}
