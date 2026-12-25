$ErrorActionPreference = 'Stop'
$base = (Resolve-Path $args[0]).Path
$first = Join-Path $base first
$second = Join-Path $base second
if (Compare-Object (Get-ChildItem $first | Get-FileHash).Hash (Get-ChildItem $second | Get-FileHash).Hash) {
    throw 'Rebuild drift'
}
Rename-Item $second 'moved report'
Set-Location $env:RUNNER_TEMP
function Check-Report($directory, $status) {
    $tool = Join-Path $base "$directory/orders-report.ps1"
    & pwsh -NoProfile -File $tool --sample --json 1> result.txt 2> error.txt
    if ($LASTEXITCODE -ne $status) { throw (Get-Content error.txt -Raw) }
    if ($status -eq 0) {
        if ((Get-Content result.txt -Raw).Trim() -ne '{"EUR":200,"USD":500}' -or (Get-Item error.txt).Length) { throw 'Output drift' }
    } elseif ((Get-Item result.txt).Length -or (Get-Content error.txt -Raw) -notmatch 'missing or linked file: orders.csv') {
        throw 'Unexpected diagnostic'
    }
}
Check-Report 'moved report' 0
Remove-Item (Join-Path $base 'moved report/orders.csv')
Check-Report 'moved report' 5
Check-Report 'first' 0
