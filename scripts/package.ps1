# Echo-Plus Windows distribution, modified 2026-12-24
[CmdletBinding()]
param([string]$Iscc = 'ISCC.exe')
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$old = @{}
$buildEnv = @{
    CARGO_TARGET_DIR = (Join-Path $repo 'target')
    CARGO_PROFILE_RELEASE_LTO = 'false'
    CARGO_PROFILE_RELEASE_OPT_LEVEL = '1'
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '64'
    CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_OPT_LEVEL = '0'
    CARGO_PROFILE_RELEASE_PANIC = 'unwind'
    CARGO_INCREMENTAL = '0'
}
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$flags = @("--remap-path-prefix=$repo=echo-plus","--remap-path-prefix=$cargoHome=cargo-home")
$buildEnv['CARGO_ENCODED_RUSTFLAGS'] = $flags -join [char]31
Push-Location $repo
try {
    $compiler = (Get-Command $Iscc -CommandType Application -ErrorAction Stop).Source
    foreach ($key in $buildEnv.Keys) {
        $old[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
        [Environment]::SetEnvironmentVariable($key, $buildEnv[$key], 'Process')
    }
    cargo build --locked --release -p echo-ui -p echo-daemon
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }
    & $compiler '.\installer\echo.iss'
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup failed.' }
    $file = Get-Item -LiteralPath '.\dist\Echo-Setup-x64.exe'
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash.ToLowerInvariant()
    "$hash  $($file.Name)" | Set-Content -Encoding ascii -LiteralPath '.\dist\SHA256SUMS.txt'
    Write-Output $file.FullName
} finally {
    foreach ($key in $old.Keys) {
        [Environment]::SetEnvironmentVariable($key, $old[$key], 'Process')
    }
    Pop-Location
}

