# Removes the install of the made script `Made` with the answer "Delete them" to its question about the person's data, and
# throws unless that data went alone. Only CI runs it, on a machine it throws away: it writes the records a runner lacks,
# by which the uninstaller finds the person, and clicks the answer in the question's own window.
param([Parameter(Mandatory)] [string] $Made)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'defines.ps1')
Assert-Ci
$defines = Read-Defines $Made

# Windows' record of who is signed in to this session, and that person's own record of their data folder.
$sid = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$session = "HKLM:\$($defines.SessionsKey)\$((Get-Process -Id $PID).SessionId)"
$person = "Registry::HKEY_USERS\$sid\$($defines.PersonKey)"
foreach ($key in $session, $person) { if (-not (Test-Path -LiteralPath $key)) { New-Item -Path $key -Force | Out-Null } }
Set-ItemProperty -LiteralPath $session -Name $defines.SessionUser -Value $sid
Set-ItemProperty -LiteralPath $person -Name $defines.PersonData -Value $env:LOCALAPPDATA

# The data: files, a folder and a link out of it. Beside it, what must stay: a file, and the folder the link leads to.
$data = Join-Path $env:LOCALAPPDATA $defines.DataDir
$beside = "$data-ci-beside.txt"
$outside = "$data-ci-outside"
$stays = $beside, (Join-Path $outside 'stays.txt')
New-Item -ItemType Directory -Force (Join-Path $data 'ci-folder'), $outside | Out-Null
foreach ($file in @($stays) + (Get-KeptFile $defines) + (Join-Path $data 'ci-folder\goes.txt')) { Set-Content -LiteralPath $file 'ci' }
New-Item -ItemType Junction -Path (Join-Path $data 'ci-link') -Target $outside | Out-Null

Add-Type -Namespace Ci -Name Window -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string kind, string title);
[DllImport("user32.dll")]
public static extern bool PostMessageW(IntPtr window, uint message, IntPtr button, IntPtr none);
'@
# Every dialog of Windows on this desktop, by its class.
function Get-Dialogs {
    $at = [IntPtr]::Zero
    while (($at = [Ci.Window]::FindWindowExW([IntPtr]::Zero, $at, '#32770', [NullString]::Value)) -ne [IntPtr]::Zero) { $at }
}
# A click on a task dialog's button (TDM_CLICK_BUTTON), here the second one, No (IDNO), which reads "Delete them".
$click = 0x466
$no = 7

# Without /SUPPRESSMSGBOXES a very silent removal still asks its question.
$before = @(Get-Dialogs)
$app = Join-Path $env:ProgramFiles $defines.Product
$p = Start-Process (Join-Path $app 'unins000.exe') -ArgumentList '/VERYSILENT', '/NORESTART' -PassThru
$null = $p.Handle
for ($i = 0; $i -lt 120 -and -not $p.WaitForExit(1000); $i++) {
    foreach ($dialog in Get-Dialogs) {
        if ($dialog -notin $before) { [void] [Ci.Window]::PostMessageW($dialog, $click, $no, [IntPtr]::Zero) }
    }
}
if (-not $p.HasExited) { throw 'the removal still waits, perhaps at another question' }
if ($p.ExitCode -ne 0) { throw "the removal exited with $($p.ExitCode)" }
$app, $data | ForEach-Object { Wait-Gone $_ }

if (Test-Path -LiteralPath $data) { throw "the person's data is still there: $((Get-ChildItem $data -Recurse -Name) -join ', ')" }
$gone = $stays | Where-Object { -not (Test-Path -LiteralPath $_) }
if ($gone) { throw "the removal also took $($gone -join ', ')" }
Remove-Item -Recurse -Force $beside, $outside
& (Join-Path $PSScriptRoot 'left.ps1') -Made $Made
if ($LASTEXITCODE) { throw 'the removal left something behind' }
"the person's data went, and nothing else"
