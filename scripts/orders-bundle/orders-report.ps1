$ErrorActionPreference = 'Stop'
function Fail-Bundle($Message) {
    [Console]::Error.WriteLine("orders-report: $Message")
    exit 5
}
if ([System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64' -or !$IsWindows) {
    Fail-Bundle 'incompatible runner'
}
foreach ($file in 'orders.csv','report.kujo','cli.kujo','kujo.exe','manifest.json','SHA256SUMS') {
    $path = Join-Path $PSScriptRoot $file
    if (!(Test-Path -LiteralPath $path -PathType Leaf) -or (Get-Item -LiteralPath $path).LinkType) {
        Fail-Bundle "missing or linked file: $file"
    }
}
$list = Join-Path $PSScriptRoot SHA256SUMS
if ((Get-FileHash -LiteralPath $list).Hash -ne '@CHECKSUM@') { Fail-Bundle 'invalid checksum list' }
foreach ($line in Get-Content -LiteralPath $list) {
    $hash, $name = $line -split '  ', 2
    if ((Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $name)).Hash -ne $hash) {
        Fail-Bundle "bundle integrity check failed for $name"
    }
}
$start = [Diagnostics.ProcessStartInfo]::new((Join-Path $PSScriptRoot 'kujo.exe'))
$start.UseShellExecute = $false
$start.WorkingDirectory = $PWD.Path
$start.Environment.Clear()
$start.Environment['SystemRoot'] = $env:SystemRoot
foreach ($word in 'run','--vm','--isolated-imports','--untrusted','--allow-fs-read') {
    $start.ArgumentList.Add($word)
}
if ($args[0] -eq '--use-env') {
    $start.Environment['ORDERS_MINIMUM'] = $env:ORDERS_MINIMUM
    $start.ArgumentList.Add('--allow-env-read')
}
$start.ArgumentList.Add((Join-Path $PSScriptRoot report.kujo))
$start.ArgumentList.Add('--')
for ($i = 0; $i -lt $args.Count; $i++) {
    if ($i -eq 0 -and $args[$i] -eq '--sample') { $start.ArgumentList.Add((Join-Path $PSScriptRoot orders.csv)) }
    else { $start.ArgumentList.Add($args[$i]) }
}
$child = [Diagnostics.Process]::Start($start)
$child.WaitForExit()
exit $child.ExitCode
