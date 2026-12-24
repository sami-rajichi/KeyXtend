# Names everything of KeyXtend an install left behind, from the names the made script holds, and exits 1 when any is
# left. The roots default to the PC's own; a test points them at a fake tree.
param(
    [Parameter(Mandatory)] [string] $Made,
    [string] $ProgramFiles = $env:ProgramFiles,
    [string] $Menu = (Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs'),
    [string] $Machine = 'HKLM:',
    [string] $User = 'HKCU:',
    [string] $Store = 'Cert:\LocalMachine\Root'
)
$ErrorActionPreference = 'Stop'

. (Join-Path $PSScriptRoot 'defines.ps1')
$defines = Read-Defines $Made
$app = Join-Path $ProgramFiles $defines.Product
$left = [System.Collections.Generic.List[string]]::new()

if (Test-Path -LiteralPath $app) { $left.Add("folder $app") }
$shell = New-Object -ComObject WScript.Shell
foreach ($link in Get-ChildItem -LiteralPath $Menu -Filter *.lnk -Recurse -ErrorAction SilentlyContinue) {
    $target = $shell.CreateShortcut($link.FullName).TargetPath
    if ($target -and $target.StartsWith($app, [StringComparison]::OrdinalIgnoreCase)) { $left.Add("shortcut $($link.FullName)") }
}
if (Test-Path -LiteralPath "$Machine\$($defines.UninstallKey)") { $left.Add("program entry $($defines.UninstallKey)") }
foreach ($root in $Machine, $User) {
    foreach ($key in $defines.RunKey, $defines.MarksKey) {
        $values = Get-ItemProperty -LiteralPath "$root\$key" -ErrorAction SilentlyContinue
        if ($values -and $null -ne $values.PSObject.Properties[$defines.RunValue]) { $left.Add("value $root\$key\$($defines.RunValue)") }
    }
}
# A certificate of ours by its mark or by its name, as a mark alone could be lost.
foreach ($cert in Get-ChildItem -LiteralPath $Store) {
    $ours = $cert.FriendlyName -eq $defines.CertMark -or $cert.Subject -eq $defines.CertSubject
    if ($ours) { $left.Add("certificate $($cert.Thumbprint) in $Store") }
}

$left | ForEach-Object { "left: $_" }
if ($left.Count) { exit 1 }
'nothing left'
