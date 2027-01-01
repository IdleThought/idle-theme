# Thin decoupled wrapper delegating theme checks and fleet audits to idle-theme-check / xtask.
$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$repoRoot = Split-Path -Parent $scriptDir
$forwardArgs = @($args)

if ($forwardArgs.Count -gt 0 -and ($forwardArgs[0] -eq "audit-consumers" -or $forwardArgs[0] -eq "consumer-check")) {
    & cargo run --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") --package xtask -- @forwardArgs
    exit $LASTEXITCODE
}

if ($forwardArgs.Count -gt 0 -and ($forwardArgs[0] -eq "check" -or $forwardArgs[0] -eq "lint")) {
    if ($forwardArgs.Count -gt 1) {
        $forwardArgs = @($forwardArgs[1..($forwardArgs.Count - 1)])
    } else {
        $forwardArgs = @()
    }
}

if (-not [string]::IsNullOrWhiteSpace($env:IDLE_THEME_CHECK_BIN)) {
    & $env:IDLE_THEME_CHECK_BIN check @forwardArgs
    exit $LASTEXITCODE
}

$onPath = Get-Command idle-theme-check -ErrorAction SilentlyContinue
if ($null -ne $onPath) {
    & $onPath.Source check @forwardArgs
    exit $LASTEXITCODE
}

$checkManifest = Join-Path $repoRoot "crates\idle-theme-check\Cargo.toml"
if (Test-Path $checkManifest) {
    & cargo run --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") --package idle-theme-check -- check @forwardArgs
    exit $LASTEXITCODE
}

& cargo xtask check-theme @forwardArgs
exit $LASTEXITCODE
