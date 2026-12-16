[CmdletBinding(SupportsShouldProcess)]
param([string]$Repository = 'cormierconsulting/proxmox-backup')
$ErrorActionPreference = 'Stop'
$pages = @(Get-ChildItem (Join-Path $PSScriptRoot '../docs/wiki') -Filter '*.md')
if (!$pages.Count) { throw 'No wiki source pages found.' }
if ($Repository -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') { throw 'Invalid repository.' }
if (!$PSCmdlet.ShouldProcess("$Repository wiki", "Publish $($pages.Count) maintained pages")) { return }
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$checkout = Join-Path $tempRoot ('pbs-plugin-wiki-' + [guid]::NewGuid())
try {
    git clone "https://github.com/$Repository.wiki.git" $checkout
    if ($LASTEXITCODE) { throw "Initialize the first wiki page at https://github.com/$Repository/wiki before publishing." }
    foreach ($page in $pages) { Copy-Item -LiteralPath $page.FullName -Destination (Join-Path $checkout $page.Name) }
    git -C $checkout add -- '*.md'
    if ($LASTEXITCODE) { throw 'Could not stage wiki pages.' }
    git -C $checkout diff --cached --quiet
    if ($LASTEXITCODE -eq 1) {
        git -C $checkout commit -m 'Update PBS plugin protocol and development documentation'
        if ($LASTEXITCODE) { throw 'Could not commit wiki pages.' }
        git -C $checkout push origin HEAD
        if ($LASTEXITCODE) { throw 'Could not push wiki pages.' }
    } elseif ($LASTEXITCODE -ne 0) { throw 'Could not inspect wiki changes.' }
    Write-Output "Wiki documentation is current: https://github.com/$Repository/wiki"
} finally {
    $resolved = [IO.Path]::GetFullPath($checkout)
    if (!$resolved.StartsWith($tempRoot, [StringComparison]::OrdinalIgnoreCase) -or
        [IO.Path]::GetFileName($resolved) -notlike 'pbs-plugin-wiki-*') { throw 'Unsafe temporary checkout path.' }
    if (Test-Path -LiteralPath $resolved) { Remove-Item -LiteralPath $resolved -Recurse -Force }
}
