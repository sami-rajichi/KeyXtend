# Checks a silent install against the names its made script holds: the program at its version, both Start-menu
# entries, the program entry, the start at sign-in, the notices, and the signature full powers adds or the simple way
# leaves out. Throws at the first fault.
param(
    [Parameter(Mandatory)] [string] $Made,
    [switch] $Full
)
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'defines.ps1')
$defines = Read-Defines $Made
$app = Join-Path $env:ProgramFiles $defines.Product
$exe = Join-Path $app $defines.Program
function Fail($why) { throw "installed: $why" }

if ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $defines.Version) { Fail "$exe is not $($defines.Version)" }
if (Test-Path -LiteralPath (Join-Path $app $defines.HelperCopy)) { Fail 'the helper left its copy' }
$entry = Get-ItemProperty -LiteralPath "HKLM:\$($defines.UninstallKey)"
if ($entry.DisplayVersion -ne $defines.Version) { Fail "the program entry says $($entry.DisplayVersion)" }
$run = (Get-ItemProperty -LiteralPath "HKLM:\$($defines.RunKey)").($defines.RunValue)
if (-not $run -or -not $run.Contains($exe)) { Fail "the start at sign-in is '$run'" }

$menu = Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'
$shell = New-Object -ComObject WScript.Shell
$links = Get-ChildItem -LiteralPath $menu -Filter *.lnk | ForEach-Object { $shell.CreateShortcut($_.FullName) } |
    Where-Object { $_.TargetPath -eq $exe }
if (@($links).Count -ne 2 -or -not ($links | Where-Object Arguments -eq $defines.SettingsFlag)) { Fail 'the Start-menu entries' }
foreach ($lang in 'en', 'fr', 'ar') {
    if (-not (Test-Path -LiteralPath (Join-Path $app "licenses\agreement-$lang.txt"))) { Fail "no $lang agreement" }
}

$certs = @(Get-ChildItem Cert:\LocalMachine\Root | Where-Object FriendlyName -eq $defines.CertMark)
$signed = (Get-AuthenticodeSignature -LiteralPath $exe).Status -eq 'Valid'
if ($Full -and ($certs.Count -ne 1 -or -not $signed)) { Fail "full powers: $($certs.Count) certificates, signed $signed" }
if (-not $Full -and ($certs.Count -ne 0 -or $signed)) { Fail "simple way: $($certs.Count) certificates, signed $signed" }
'installed as expected'
