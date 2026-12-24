# Removes the install of the made script `Made` without questions, and throws unless the person's data, which install.ps1
# left, stays and nothing else of ours does. Only CI runs it, on a machine it throws away.
param([Parameter(Mandatory)] [string] $Made)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'defines.ps1')

$defines = Read-Defines $Made
$app = Join-Path $env:ProgramFiles $defines.Product
$p = Start-Process (Join-Path $app 'unins000.exe') -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "the removal exited with $($p.ExitCode)" }
# The uninstaller hands over to a copy of itself, so its folder may go a moment after it returns.
for ($i = 0; $i -lt 60 -and (Test-Path -LiteralPath $app); $i++) { Start-Sleep -Seconds 1 }

$kept = Get-KeptFile $defines
if (-not (Test-Path -LiteralPath $kept)) { throw 'the removal deleted the data it should keep' }
Remove-Item -Recurse -Force (Split-Path $kept)
& (Join-Path $PSScriptRoot 'left.ps1') -Made $Made
if ($LASTEXITCODE) { throw 'the removal left something behind' }
