# Throws anywhere but on GitHub's machines, which are thrown away: on a person's PC such a check would change or delete
# their own KeyXtend and its data.
function Assert-Ci {
    if ($env:GITHUB_ACTIONS -ne 'true') { throw 'this check changes the PC it runs on, so it runs only where GITHUB_ACTIONS is true' }
}

# Reads what the made script `$Made` calls its values: every `#define Name 'value'`, with its doubled quotes made single.
function Read-Defines([string] $Made) {
    $defines = @{}
    foreach ($line in Get-Content -LiteralPath $Made -Encoding UTF8) {
        if ($line -match "^#define (\w+) '(.*)'$") { $defines[$Matches[1]] = $Matches[2] -replace "''", "'" }
    }
    $defines
}

# The file that stands for the person's own data, which an update and a removal keep.
function Get-KeptFile($defines) { Join-Path $env:LOCALAPPDATA "$($defines.DataDir)\ci-kept.txt" }

# Waits until the removal took `$Folder`: the uninstaller hands over to a copy of itself, so a folder may go a moment
# after it returns.
function Wait-Gone([string] $Folder) {
    for ($i = 0; $i -lt 60 -and (Test-Path -LiteralPath $Folder); $i++) { Start-Sleep -Seconds 1 }
}
