# Builds the stage and the installer, and copies the installer with its made script to `Out`. Only CI runs it, as a test
# version in `Version` changes the workspace's version and lock file in its own checkout; a release gives none.
param(
    [string] $Version,
    [Parameter(Mandatory)] [string] $Out
)
$ErrorActionPreference = 'Stop'

if ($Version) {
    $manifest = Get-Content -LiteralPath Cargo.toml -Raw
    $changed = $manifest -replace '(?m)(^\[workspace\.package\]\r?\nversion = )"[^"]*"', "`$1`"$Version`""
    if ($changed -eq $manifest) { throw 'the workspace version line was not found' }
    [System.IO.File]::WriteAllText((Resolve-Path Cargo.toml), $changed)

    cargo update --workspace
    if ($LASTEXITCODE) { throw 'cargo update failed' }
}
cargo xtask stage
if ($LASTEXITCODE) { throw 'the stage failed' }
cargo xtask dist windows
if ($LASTEXITCODE) { throw 'the installer failed' }

New-Item -ItemType Directory -Force $Out | Out-Null
Copy-Item -LiteralPath (Get-ChildItem target/dist -Filter *.exe).FullName -Destination $Out
Copy-Item -LiteralPath target/dist/make/kx.iss -Destination $Out
