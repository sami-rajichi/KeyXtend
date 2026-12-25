# Runs the installer that build.ps1 put in the folder `From`, with the switches `More` where some are given, on a machine
# CI throws away. It throws unless the install ends well and keeps the person's data; with `Refused`, unless it is refused
# with that exit code.
param(
    [Parameter(Mandatory)] [string] $From,
    [string[]] $More,
    [int] $Refused
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'defines.ps1')
Assert-Ci

$kept = Get-KeptFile (Read-Defines (Join-Path $From 'kx.iss'))
$had = Test-Path -LiteralPath $kept
$setup = Get-ChildItem -LiteralPath $From -Filter *.exe
$opts = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/SP-') + @($More | Where-Object { $_ })
$p = Start-Process $setup.FullName -ArgumentList $opts -Wait -PassThru
if ($Refused) {
    if ($p.ExitCode -ne $Refused) { throw "$($setup.Name) exited with $($p.ExitCode), not $Refused" }
    return
}
if ($p.ExitCode -ne 0) { throw "$($setup.Name) exited with $($p.ExitCode)" }
if ($had -and -not (Test-Path -LiteralPath $kept)) { throw 'the update deleted the data it should keep' }
New-Item -ItemType Directory -Force (Split-Path $kept) | Out-Null
Set-Content -LiteralPath $kept 'kept'
