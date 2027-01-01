param([switch]$Test)
$ErrorActionPreference='Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    if($Test){
        & cargo test --locked
        if($LASTEXITCODE){throw 'Tests failed'}
        & cargo clippy --all-targets --locked -- -D warnings
        if($LASTEXITCODE){throw 'Clippy failed'}
    }
    & cargo build --release --locked
    if($LASTEXITCODE){throw 'Build failed'}
    New-Item -ItemType Directory -Force -Path 'build' | Out-Null
    Copy-Item -LiteralPath 'target\release\kausshair.exe' -Destination 'build\Kausshair.exe' -Force
    Write-Output (Join-Path $PSScriptRoot 'build\Kausshair.exe')
} finally { Pop-Location }
