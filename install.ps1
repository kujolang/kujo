# Kujo native Windows ecosystem installer.
# Compatible with Windows PowerShell 5.1 and PowerShell 7+.
# Mirrors install.sh semantics, checksum verification, and profile catalog.

[CmdletBinding()]
param(
    [switch]$Core,
    [string[]]$Group = @(),
    [switch]$All,
    [string]$Package = "",
    [switch]$RuntimeOnly,
    [switch]$List,
    [string]$Ref = "",
    [string[]]$RepoRef = @(),
    [string]$ReleaseManifest = "",
    [string]$Prefix = "",
    [string]$BinDir = "",
    [string]$Version = "",
    [switch]$Source,
    [switch]$WithDeps,
    [switch]$DryRun,
    [switch]$NoModifyPath,
    [switch]$Help
)

$ErrorActionPreference = "Stop"
$Script:SavedProgressPreference = $ProgressPreference
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

function Get-EnvValue([string]$Name, [string]$Default) {
    $value = [Environment]::GetEnvironmentVariable($Name)
    if ([string]::IsNullOrEmpty($value)) { return $Default }
    return $value
}

$Script:Utf8NoBom = [System.Text.UTF8Encoding]::new($false)
$Script:InstallerVersion = Get-EnvValue "KUJO_INSTALL_VERSION" "0.1.0"
$Script:Owner = Get-EnvValue "KUJO_GITHUB_OWNER" "kujolang"
$Script:DefaultRef = Get-EnvValue "KUJO_ECOSYSTEM_REF" "main"
$Script:ReleaseVersion = Get-EnvValue "KUJO_RELEASE_VERSION" "v1.11.0"
$Script:ReleaseBaseUrl = Get-EnvValue "KUJO_RELEASE_BASE_URL" ""
$Script:SelectedRef = $Script:DefaultRef
$Script:PrefixPath = ""
$Script:BinPath = ""
$Script:RepoRefOverrides = [ordered]@{}
$Script:SelectedGroups = @("core", "operating")
$Script:GroupExplicit = $false
$Script:InstallPackage = ""
$Script:RuntimeOnlyFlag = $false
$Script:DryRunFlag = $false
$Script:InstallSource = $false
$Script:WithDepsFlag = $false
$Script:NoModifyPathFlag = $false
$Script:KujoSourceKind = "none"
$Script:VerifiedVersionOutput = @()
$Script:InstallTempPaths = New-Object 'System.Collections.Generic.List[string]'

function Die([string]$Message) {
    throw "install.ps1: $Message"
}

function Log([string]$Message) {
    Write-Output "[kujo-install] $Message"
}

function Cleanup-InstallTemp {
    foreach ($path in @($Script:InstallTempPaths)) {
        if (Test-Path -LiteralPath $path) {
            Remove-Item -LiteralPath $path -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    $Script:InstallTempPaths.Clear()
}

function New-InstallTempDir([string]$Label) {
    $root = Get-EnvValue "TEMP" ""
    if ([string]::IsNullOrEmpty($root)) { $root = Get-EnvValue "TMP" "" }
    if ([string]::IsNullOrEmpty($root)) { $root = [IO.Path]::GetTempPath() }
    # Keep temp directory names short so deep archive paths stay well below
    # Windows MAX_PATH (260 chars) on PowerShell 5.1 / .NET Framework.
    $path = Join-Path $root ("kj-" + [guid]::NewGuid().ToString("N").Substring(0, 8))
    New-Item -ItemType Directory -Path $path -Force | Out-Null
    $Script:InstallTempPaths.Add($path)
    return $path
}

function Write-Utf8NoBom([string]$Path, [string]$Content) {
    $parent = Split-Path -Parent $Path
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    [IO.File]::WriteAllText($Path, $Content, $Script:Utf8NoBom)
}

function Show-Usage {
    [Console]::Out.Write(@'
Kujo ecosystem installer for Windows (PowerShell 5.1 and PowerShell 7+)

Usage:
  powershell -ExecutionPolicy Bypass -File install.ps1 [options]
  irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex

The default profile installs Kujo, the local package foundation, the validated
agent context/proof tools, and the Kujo skills, agents, and workflow packs.

Profiles:
  -Core                  Foundation and everyday agent-development tools (default)
  -Group <name>          Add one profile: agent, ai, quality, showcases, or operating
  -Package <name>        Install one dependency closure (currently: dispatch)
  -All                   Install every profile (the kitchen sink)
  -List                  Show the profile catalog and exit
  -RuntimeOnly           Install only kujo.exe (skip ecosystem sources and shims)

Install options:
  -Ref <ref>             Git ref for source repos (default: main)
  -RepoRef <repo=ref>    Override one repository ref (repeatable)
  -ReleaseManifest <path-or-url>
                         Load immutable repo=ref pins before installing
  -Prefix <dir>          Install root (default: %USERPROFILE%\.kujo)
  -BinDir <dir>          User command directory (default: <Prefix>\bin)
  -Version <tag>         Release tag for the prebuilt runtime (default: v1.11.0)
  -Source                Build Kujo from source instead of a release artifact
  -WithDeps              Install optional Node dependencies for app/tool repos
  -DryRun                Print actions without downloading or writing files
  -NoModifyPath          Do not modify the User PATH environment variable
  -Help                  Show this help

Environment overrides:
  KUJO_INSTALL_VERSION, KUJO_ECOSYSTEM_REF, KUJO_RELEASE_VERSION,
  KUJO_INSTALL_ROOT, KUJO_BIN_DIR, KUJO_GITHUB_OWNER,
  KUJO_NO_MODIFY_PATH, KUJO_RUNTIME_ONLY,
  KUJO_GITHUB_TOKEN (sent only to supported GitHub hosts)
'@)
    [Console]::Out.WriteLine()
}

function Get-ProfileCatalog {
    return @'
core       kujo kennel spec eval scout scent packwrite runledger casefile patchbrief changebucket muzzle mcp kujo-skills kujo-agents kujo-workflows
ai         ai-sdk agents-sdk dispatch watchdog mcp rag relay
agent      eval runledger kujo-skills kujo-agents kujo-workflows ai-sdk agents-sdk dispatch watchdog mcp rag relay workcell
quality    concord shipcheck fence redact lens tribunal workcell howl
showcases  ssg cms crud-api ai-chat intake site-kit
operating  kujo-skills kujo-agents kujo-workflows
'@
}

function Show-Catalog {
    [Console]::Out.Write(@'
Kujo ecosystem profiles

core       Everyday local-first development: runtime, package management,
           task contracts, context, agent packs, proof, and run receipts.
ai         Provider and agent infrastructure: AI SDK, Agents SDK, Dispatch,
           Watchdog, MCP, RAG, and Relay.
agent      Focused owned-agent environment: SDKs, workflows, connectivity,
           retrieval, observability, and bounded execution.
quality    Architecture, release, privacy, browser, sandbox, governance,
           and evidence rendering tools.
showcases  Copyable applications and design/publishing surfaces.
operating  The skills, agent contracts, and runnable workflow collection.

The default is core plus operating. -All selects every profile.
Source repos are installed under the prefix; only repos with a stable launcher
receive a command shim in the bin directory.

Catalog entries:
'@)
    [Console]::Out.WriteLine()
    (Get-ProfileCatalog) -split "`n" | ForEach-Object {
        if ($_.Trim().Length -gt 0) { [Console]::Out.WriteLine("  " + $_) }
    }
}

function Get-KnownRepos {
    return @(
        "kujo", "kennel", "spec", "eval", "scout", "scent", "packwrite",
        "runledger", "casefile", "patchbrief", "changebucket", "muzzle",
        "kujo-skills", "kujo-agents", "kujo-workflows", "ai-sdk",
        "agents-sdk", "dispatch", "watchdog", "mcp", "rag", "relay",
        "concord", "shipcheck", "fence", "redact", "lens", "tribunal",
        "workcell", "howl", "ssg", "cms", "crud-api", "ai-chat",
        "intake", "site-kit"
    )
}

function Test-KnownRepo([string]$Repo) {
    return (Get-KnownRepos) -ccontains $Repo
}

function Test-ValidRef([string]$Value) {
    if ([string]::IsNullOrWhiteSpace($Value) -or $Value.StartsWith("-")) { return $false }
    if ($Value -cnotmatch '^[A-Za-z0-9][A-Za-z0-9._/-]*$') { return $false }
    if ($Value.Contains("..")) { return $false }
    return $true
}

function Set-RepoRef([string]$Assignment) {
    $separator = $Assignment.IndexOf('=')
    if ($separator -lt 1 -or $separator -eq ($Assignment.Length - 1)) {
        Die "repository ref must use repo=ref: $Assignment"
    }
    $repo = $Assignment.Substring(0, $separator)
    $selectedRef = $Assignment.Substring($separator + 1)
    if (-not (Test-KnownRepo $repo)) { Die "unknown repository in ref override: $repo" }
    if (-not (Test-ValidRef $selectedRef)) { Die "invalid ref for ${repo}: $selectedRef" }
    if ($Script:RepoRefOverrides.Contains($repo)) { Die "duplicate repository ref override: $repo" }
    $Script:RepoRefOverrides[$repo] = $selectedRef
}

function Get-RepoRef([string]$Repo) {
    if ($Script:RepoRefOverrides.Contains($Repo)) { return $Script:RepoRefOverrides[$Repo] }
    return $Script:SelectedRef
}

function Test-GitHubHost([string]$Url) {
    return ($Url -cmatch '^https://(github\.com|api\.github\.com|raw\.githubusercontent\.com|codeload\.github\.com)(/|$)')
}

function Get-AuthHeaders([string]$Url) {
    $headers = @{}
    $token = [Environment]::GetEnvironmentVariable("KUJO_GITHUB_TOKEN")
    if (-not [string]::IsNullOrEmpty($token) -and (Test-GitHubHost $Url)) {
        $headers["Authorization"] = "Bearer $token"
    }
    return $headers
}

function Download-File([string]$Url, [string]$OutFile, [switch]$AllowFailure) {
    if (-not ($Url -cmatch '^https://')) { Die "downloads must use HTTPS: $Url" }
    $headers = Get-AuthHeaders $Url
    $parent = Split-Path -Parent $OutFile
    if ($parent -and -not (Test-Path -LiteralPath $parent)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $lastError = ""
    # Prefer native curl.exe (built into Windows 10/11): streams directly to
    # disk at full bandwidth, avoids PS 5.1 Invoke-WebRequest buffering/progress
    # overhead, and handles IPv4/IPv6 fallback on NAT64 networks.
    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
    if ($null -ne $curl) {
        $curlArgs = @(
            "-fsSL",
            "--retry", "3",
            "--retry-delay", "1",
            "--connect-timeout", "15",
            "--max-time", "300",
            "--proto-redir", "=https",
            "--output", $OutFile
        )
        if ($headers.ContainsKey("Authorization")) {
            $token = [Environment]::GetEnvironmentVariable("KUJO_GITHUB_TOKEN")
            $curlArgs += @("-H", "Authorization: Bearer $token")
        }
        $curlArgs += $Url
        & $curl.Source @curlArgs 2>$null
        if ($LASTEXITCODE -eq 0 -and (Test-Path -LiteralPath $OutFile)) { return $true }
        $lastError = "curl.exe exited with code $LASTEXITCODE"
        if (Test-Path -LiteralPath $OutFile) {
            Remove-Item -LiteralPath $OutFile -Force -ErrorAction SilentlyContinue
        }
    }
    for ($attempt = 1; $attempt -le 3; $attempt++) {
        try {
            Invoke-WebRequest -Uri $Url -OutFile $OutFile -UseBasicParsing -Headers $headers -TimeoutSec 60
            return $true
        } catch {
            $lastError = $_.Exception.Message
            if (Test-Path -LiteralPath $OutFile) {
                Remove-Item -LiteralPath $OutFile -Force -ErrorAction SilentlyContinue
            }
            if ($attempt -lt 3) { Start-Sleep -Seconds ([Math]::Pow(2, $attempt - 1)) }
        }
    }
    if ($AllowFailure) { return $false }
    Die "download failed after 3 attempts: $Url ($lastError)"
}

function Expand-ZipArchive([string]$Archive, [string]$DestinationDir) {
    if (-not (Test-Path -LiteralPath $DestinationDir)) {
        New-Item -ItemType Directory -Path $DestinationDir -Force | Out-Null
    }
    # Prefer Windows built-in bsdtar (tar.exe) when available: extracts ZIPs in
    # native code and handles deep repository paths without .NET MAX_PATH errors.
    $tar = Get-Command tar.exe -ErrorAction SilentlyContinue
    if ($null -ne $tar) {
        & $tar.Source -xf $Archive -C $DestinationDir 2>$null
        if ($LASTEXITCODE -eq 0) { return }
        Get-ChildItem -LiteralPath $DestinationDir -Force -ErrorAction SilentlyContinue |
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    }
    try {
        Add-Type -AssemblyName System.IO.Compression.FileSystem -ErrorAction Stop
        [System.IO.Compression.ZipFile]::ExtractToDirectory($Archive, $DestinationDir)
    } catch {
        Expand-Archive -LiteralPath $Archive -DestinationPath $DestinationDir -Force
    }
}

function Load-ReleaseManifest([string]$Source) {
    $manifestFile = $Source
    if ($Source -cmatch '^https://') {
        $tempDir = New-InstallTempDir "manifest"
        $manifestFile = Join-Path $tempDir "release.refs"
        Download-File $Source $manifestFile | Out-Null
    } elseif ($Source -cmatch '^http://') {
        Die "release manifests must use HTTPS or a local file"
    }
    if (-not (Test-Path -LiteralPath $manifestFile -PathType Leaf)) {
        Die "release manifest not found: $Source"
    }
    $lineNumber = 0
    foreach ($rawLine in [IO.File]::ReadAllLines($manifestFile)) {
        $lineNumber++
        $line = ($rawLine -split '#', 2)[0].Trim()
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        if (-not $line.Contains('=')) { Die "invalid release manifest entry at line $lineNumber" }
        Set-RepoRef $line
    }
}

function Require-PackagePins {
    if ($Script:InstallPackage -ne "dispatch" -or -not $Script:ReleaseManifest) { return }
    foreach ($repo in @("kujo", "ai-sdk", "agents-sdk", "dispatch")) {
        if (-not $Script:RepoRefOverrides.Contains($repo)) {
            Die "Dispatch release manifest is missing required repository pin: $repo"
        }
    }
}

function Get-UniqueBackupPath([string]$Base, [string]$Extension) {
    $candidate = $Base + "." + (Get-Date -Format "yyyyMMddHHmmssfff") + $Extension
    while (Test-Path -LiteralPath $candidate) {
        $candidate = $Base + "." + (Get-Date -Format "yyyyMMddHHmmssfff") + "-" + [guid]::NewGuid().ToString("N").Substring(0, 6) + $Extension
    }
    return $candidate
}

function Get-RepoDir([string]$Repo) {
    return Join-Path (Join-Path $Script:PrefixPath "sources") $Repo
}

function Get-CodeloadUrl([string]$Repo, [string]$SelectedRef) {
    $base = "https://codeload.github.com/$($Script:Owner)/$Repo/zip"
    if ($SelectedRef -cmatch '^refs/') { return "$base/$SelectedRef" }
    if ($SelectedRef -cmatch '^v[0-9]' -or $SelectedRef -cmatch '^[0-9]+\.[0-9]+') {
        return "$base/refs/tags/$SelectedRef"
    }
    if ($SelectedRef -cmatch '^[0-9a-fA-F]{8,}$') { return "$base/$SelectedRef" }
    return "$base/refs/heads/$SelectedRef"
}

function Get-RepoInstallKind([string]$Destination) {
    $kindFile = Join-Path $Destination ".kujo-install-kind"
    if (Test-Path -LiteralPath $kindFile -PathType Leaf) {
        return (Get-Content -LiteralPath $kindFile -TotalCount 1).Trim()
    }
    return ""
}

function Fetch-Repo([string]$Repo) {
    $selectedRef = Get-RepoRef $Repo
    $destination = Get-RepoDir $Repo
    $marker = Join-Path $destination ".kujo-install-ref"
    $kindMarker = Join-Path $destination ".kujo-install-kind"
    $installedKind = Get-RepoInstallKind $destination
    $hasFullSource = ($installedKind -ceq "source")
    if ($hasFullSource -and $Repo -ceq "kujo") {
        $hasFullSource = Test-Path -LiteralPath (Join-Path $destination "Cargo.toml") -PathType Leaf
    }
    if ((Test-Path -LiteralPath $marker -PathType Leaf) -and
        $hasFullSource -and
        ((Get-Content -LiteralPath $marker -TotalCount 1).Trim() -ceq $selectedRef)) {
        if ($Repo -ceq "kujo") { $Script:KujoSourceKind = "source" }
        Log "$Repo already installed at ref $selectedRef"
        return
    }
    if ($Script:DryRunFlag) {
        Log "would download $($Script:Owner)/$Repo at $selectedRef"
        return
    }
    $tempDir = New-InstallTempDir ("source-" + $Repo)
    $archive = Join-Path $tempDir "s.zip"
    $extractDir = Join-Path $tempDir "x"
    New-Item -ItemType Directory -Path $extractDir -Force | Out-Null

    Log "downloading $($Script:Owner)/$Repo at $selectedRef"
    Download-File (Get-CodeloadUrl $Repo $selectedRef) $archive | Out-Null
    Expand-ZipArchive $archive $extractDir
    $topDirs = @(Get-ChildItem -LiteralPath $extractDir -Force -Directory)
    if ($topDirs.Count -ne 1) { Die "GitHub archive for $Repo did not contain a single source directory" }

    $parent = Split-Path -Parent $destination
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
    if (Test-Path -LiteralPath $destination) {
        $backup = Get-UniqueBackupPath (Join-Path $parent "$Repo.previous") ""
        Move-Item -LiteralPath $destination -Destination $backup -Force
    }
    Move-Item -LiteralPath $topDirs[0].FullName -Destination $destination -Force
    Write-Utf8NoBom $marker ($selectedRef + "`n")
    Write-Utf8NoBom $kindMarker ("source`n")
    if ($Repo -ceq "kujo") { $Script:KujoSourceKind = "source" }
}

function Verify-Sha256([string]$Archive, [string]$ChecksumFile) {
    if (-not (Test-Path -LiteralPath $ChecksumFile -PathType Leaf)) {
        Die "release artifact downloaded but checksum is unavailable"
    }
    $firstLine = (Get-Content -LiteralPath $ChecksumFile -TotalCount 1)
    $expected = ($firstLine -split '\s+')[0].ToLowerInvariant()
    if ($expected -cnotmatch '^[0-9a-f]{64}$') {
        Die "invalid SHA-256 checksum file: $ChecksumFile"
    }
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $Archive).Hash.ToLowerInvariant()
    if ($actual -cne $expected) { Die "checksum mismatch for Kujo release artifact" }
}

function Test-KujoExecutable([string]$ExecutablePath) {
    if (-not (Test-Path -LiteralPath $ExecutablePath -PathType Leaf)) {
        Die "kujo.exe not found for verification: $ExecutablePath"
    }
    $output = $null
    try {
        $output = & $ExecutablePath --version
    } catch {
        Die "kujo.exe failed version verification: $($_.Exception.Message)"
    }
    if ($LASTEXITCODE -ne 0) {
        Die "kujo.exe failed version verification (exit code $LASTEXITCODE)"
    }
    return @($output)
}

function Publish-KujoBinary([string]$Source) {
    $bin = [IO.Path]::GetFullPath($Script:BinPath)
    New-Item -ItemType Directory -Path $bin -Force | Out-Null
    $stageDir = Join-Path $bin (".kujo-stage-" + [guid]::NewGuid().ToString("N"))
    $backupPath = ""
    New-Item -ItemType Directory -Path $stageDir -Force | Out-Null
    try {
        $stagedExe = Join-Path $stageDir "kujo.exe"
        Copy-Item -LiteralPath $Source -Destination $stagedExe -Force
        # Verify the replacement candidate before modifying any existing executable.
        Test-KujoExecutable $stagedExe | Out-Null

        $target = Join-Path $bin "kujo.exe"
        if (Test-Path -LiteralPath $target) {
            $backupPath = Get-UniqueBackupPath (Join-Path $bin "kujo.exe.previous") ""
            Move-Item -LiteralPath $target -Destination $backupPath -Force
        }
        try {
            Move-Item -LiteralPath $stagedExe -Destination $target -Force
            # Keep the previous executable until the replacement passes verification at $target.
            $versionOutput = Test-KujoExecutable $target
        } catch {
            if ($backupPath -and (Test-Path -LiteralPath $backupPath)) {
                if (Test-Path -LiteralPath $target) {
                    Remove-Item -LiteralPath $target -Force -ErrorAction SilentlyContinue
                }
                Move-Item -LiteralPath $backupPath -Destination $target -Force
                $backupPath = ""
            }
            throw
        }
        if ($backupPath -and (Test-Path -LiteralPath $backupPath)) {
            Remove-Item -LiteralPath $backupPath -Force -ErrorAction SilentlyContinue
        }
        return @($versionOutput)
    } finally {
        if (Test-Path -LiteralPath $stageDir) {
            Remove-Item -LiteralPath $stageDir -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
}

function Get-WindowsTarget {
    # Under 32-bit PowerShell on x64 Windows, PROCESSOR_ARCHITEW6432 holds the
    # native OS architecture while PROCESSOR_ARCHITECTURE reports x86.
    $arch = Get-EnvValue "PROCESSOR_ARCHITEW6432" ""
    if ([string]::IsNullOrWhiteSpace($arch)) { $arch = Get-EnvValue "PROCESSOR_ARCHITECTURE" "" }
    if ($arch -ceq "X64" -or $arch -ceq "AMD64") { return "windows-x64" }
    Die "unsupported Windows architecture '$arch': prebuilt Windows releases target windows-x64; use -Source to build from source (requires Rust, Visual Studio C++ Build Tools, and Perl such as Strawberry Perl for vendored OpenSSL)"
}

function Install-KujoFromRelease([string]$ReleaseTag, [bool]$AllowUnavailable) {
    $target = Get-WindowsTarget
    $asset = "kujo-$ReleaseTag-$target.zip"
    if ($Script:ReleaseBaseUrl) {
        $baseUrl = $Script:ReleaseBaseUrl.TrimEnd('/')
        if (-not ($baseUrl -cmatch '^https://')) { Die "KUJO_RELEASE_BASE_URL must use HTTPS" }
    } else {
        $baseUrl = "https://github.com/$($Script:Owner)/kujo/releases/download/$ReleaseTag"
    }
    $tempDir = New-InstallTempDir "release"
    $archive = Join-Path $tempDir $asset
    $checksumFile = "$archive.sha256"

    $downloaded = Download-File "$baseUrl/$asset" $archive -AllowFailure:$AllowUnavailable
    if (-not $downloaded) {
        if ($AllowUnavailable) { return $null }
        Die "release artifact unavailable: $asset"
    }
    Download-File "$baseUrl/$asset.sha256" $checksumFile | Out-Null
    Verify-Sha256 $archive $checksumFile

    $extractDir = Join-Path $tempDir "extract"
    New-Item -ItemType Directory -Path $extractDir -Force | Out-Null
    Expand-ZipArchive $archive $extractDir
    $extractedExe = Join-Path $extractDir "kujo.exe"
    if (-not (Test-Path -LiteralPath $extractedExe -PathType Leaf)) {
        Die "Kujo release artifact did not contain a file named kujo.exe"
    }
    $extras = @(Get-ChildItem -LiteralPath $extractDir -Force | Where-Object { $_.Name -ine 'kujo.exe' })
    if ($extras.Count -gt 0) { Die "Kujo release artifact contained unexpected files" }
    return $extractedExe
}

function Find-CommandPath([string]$Name) {
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue
    if ($null -eq $cmd) { return "" }
    return $cmd.Source
}

function Install-KujoFromSource {
    # Automatic release fallback bypasses the explicit -Source preflight.
    $cargo = Find-CommandPath "cargo"
    if ([string]::IsNullOrEmpty($cargo)) {
        Die "required command not found: cargo (Windows source builds require the Rust MSVC toolchain, Visual Studio C++ Build Tools, and Perl such as Strawberry Perl for vendored OpenSSL)"
    }
    Fetch-Repo "kujo"
    $selectedRef = Get-RepoRef "kujo"
    Log "building Kujo from source at ref $selectedRef"
    if ($Script:DryRunFlag) { return }
    $sourceDir = Get-RepoDir "kujo"
    Push-Location $sourceDir
    try {
        & cargo build --release --locked
        if ($LASTEXITCODE -ne 0) { Die "cargo build --release --locked failed in $sourceDir" }
    } finally {
        Pop-Location
    }
    $built = Join-Path $sourceDir "target\release\kujo.exe"
    if (-not (Test-Path -LiteralPath $built -PathType Leaf)) {
        Die "source build did not produce $built"
    }
    $Script:VerifiedVersionOutput = @(Publish-KujoBinary $built)
    Log "installed source-built Kujo to $($Script:BinPath)\kujo.exe"
}

function Fetch-KujoModules {
    # Prebuilt binary installs only need the shared modules/*.kujo files (~75 KB)
    # rather than the full 150+ MB kujo source archive (which includes vendor/).
    $selectedRef = Get-RepoRef "kujo"
    $destination = Get-RepoDir "kujo"
    $modulesDir = Join-Path $destination "modules"
    $marker = Join-Path $destination ".kujo-install-ref"
    $kindMarker = Join-Path $destination ".kujo-install-kind"
    $installedKind = Get-RepoInstallKind $destination
    if ((Test-Path -LiteralPath $marker -PathType Leaf) -and
        ($installedKind -ceq "modules" -or $installedKind -ceq "source") -and
        (Test-Path -LiteralPath (Join-Path $modulesDir "cli.kujo") -PathType Leaf) -and
        ((Get-Content -LiteralPath $marker -TotalCount 1).Trim() -ceq $selectedRef)) {
        $Script:KujoSourceKind = $installedKind
        Log "kujo ($installedKind) already installed at ref $selectedRef"
        return
    }
    if ($Script:DryRunFlag) {
        Log "would download shared Kujo modules from $($Script:Owner)/kujo at $selectedRef"
        return
    }
    $tempDir = New-InstallTempDir "kujo-modules"
    $stagedModules = Join-Path $tempDir "modules"
    New-Item -ItemType Directory -Path $stagedModules -Force | Out-Null
    $baseRaw = "https://raw.githubusercontent.com/$($Script:Owner)/kujo/$selectedRef/modules"
    Log "downloading shared Kujo modules at $selectedRef"
    $cliOk = Download-File "$baseRaw/cli.kujo" (Join-Path $stagedModules "cli.kujo") -AllowFailure
    if (-not $cliOk) {
        Log "lightweight module fetch unavailable for $selectedRef; falling back to full kujo source archive"
        Fetch-Repo "kujo"
        return
    }
    foreach ($moduleName in @("awk.kujo", "du.kujo", "find.kujo", "jq.kujo", "search.kujo")) {
        Download-File "$baseRaw/$moduleName" (Join-Path $stagedModules $moduleName) -AllowFailure | Out-Null
    }
    $parent = Split-Path -Parent $destination
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
    if ((Test-Path -LiteralPath $destination) -and ($installedKind -cne "modules")) {
        $backup = Get-UniqueBackupPath (Join-Path $parent "kujo.previous") ""
        Move-Item -LiteralPath $destination -Destination $backup -Force
    }
    New-Item -ItemType Directory -Path $modulesDir -Force | Out-Null
    Copy-Item -Path (Join-Path $stagedModules "*.kujo") -Destination $modulesDir -Force
    Write-Utf8NoBom $marker ($selectedRef + "`n")
    Write-Utf8NoBom $kindMarker ("modules`n")
    $Script:KujoSourceKind = "modules"
}

function Install-Kujo {
    $selectedRef = Get-RepoRef "kujo"
    $releaseTag = if ($selectedRef -eq "main") { $Script:ReleaseVersion } else { $selectedRef }
    if ($Script:DryRunFlag) {
        if ($Script:InstallSource) {
            Log "would build Kujo from source at ref $selectedRef"
        } else {
            Log "would download and verify Kujo release $releaseTag"
        }
        return
    }
    if ($Script:InstallSource) { Install-KujoFromSource; return }

    $allowFallback = ($selectedRef -ne "main") -and -not $Script:ReleaseBaseUrl
    $extractedExe = Install-KujoFromRelease $releaseTag $allowFallback
    if ($null -eq $extractedExe) {
        Log "release artifact unavailable for $releaseTag; falling back to a source build"
        Install-KujoFromSource
        return
    }
    $Script:VerifiedVersionOutput = @(Publish-KujoBinary $extractedExe)
    if (-not $Script:RuntimeOnlyFlag) {
        # Ecosystem tools import modules/cli.kujo; fetch only shared modules
        # instead of downloading the 150+ MB vendored source archive.
        Fetch-KujoModules
    }
    Log "installed Kujo $releaseTag (windows-x64) to $($Script:BinPath)\kujo.exe"
}

function ConvertTo-CmdLiteral([string]$Value) {
    return $Value.Replace('%', '%%')
}

function Make-KujoShim([string]$CommandName, [string]$Repo, [string]$Entrypoint, [string]$Mode) {
    $shim = Join-Path $Script:BinPath ($CommandName + ".cmd")
    if ($Script:DryRunFlag) { Log "would install command shim $shim"; return }
    $binExe = ConvertTo-CmdLiteral ([IO.Path]::GetFullPath((Join-Path $Script:BinPath "kujo.exe")))
    $sourceDir = ConvertTo-CmdLiteral ([IO.Path]::GetFullPath((Get-RepoDir $Repo)))
    $entry = ConvertTo-CmdLiteral ($Entrypoint.Replace('/', '\'))
    $lines = New-Object 'System.Collections.Generic.List[string]'
    $lines.Add("@echo off")
    $lines.Add("setlocal")
    if ($Repo -eq "dispatch") {
        $aiSdkDir = ConvertTo-CmdLiteral ([IO.Path]::GetFullPath((Get-RepoDir "ai-sdk")))
        $lines.Add("set `"DISPATCH_ROOT=$sourceDir`"")
        $lines.Add("if not defined AI_SDK_PATH set `"AI_SDK_PATH=$aiSdkDir`"")
        $lines.Add("if not defined DISPATCH_SDK_BRIDGE_SCRIPT set `"DISPATCH_SDK_BRIDGE_SCRIPT=$sourceDir\bridge_chat.kujo`"")
    }
    $interpreter = ""
    if ($Mode -eq "interpreter") { $interpreter = " --interpreter" }
    $lines.Add("`"$binExe`" run `"$sourceDir\$entry`"$interpreter -- %*")
    $lines.Add("exit /b %ERRORLEVEL%")
    Write-Utf8NoBom $shim (($lines -join "`r`n") + "`r`n")
}

function Find-GitBash {
    $candidates = @()
    if ($env:ProgramFiles) { $candidates += (Join-Path $env:ProgramFiles "Git\bin\bash.exe") }
    if (${env:ProgramFiles(x86)}) { $candidates += (Join-Path ${env:ProgramFiles(x86)} "Git\bin\bash.exe") }
    if ($env:LOCALAPPDATA) { $candidates += (Join-Path $env:LOCALAPPDATA "Programs\Git\bin\bash.exe") }
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
    $found = Get-Command bash.exe -ErrorAction SilentlyContinue
    if ($null -ne $found -and $found.Source -notmatch '\\System32\\') { return $found.Source }
    return ""
}

function Make-ShellShim([string]$CommandName, [string]$Repo, [string]$Entrypoint) {
    $shim = Join-Path $Script:BinPath ($CommandName + ".cmd")
    if ($Script:DryRunFlag) { Log "would install command shim $shim"; return }
    $sourceDirFull = [IO.Path]::GetFullPath((Get-RepoDir $Repo))
    $sourceDir = ConvertTo-CmdLiteral $sourceDirFull
    $entryWindows = $Entrypoint.Replace('/', '\')
    $lines = New-Object 'System.Collections.Generic.List[string]'
    $lines.Add("@echo off")
    $lines.Add("setlocal")
    $lines.Add("cd /d `"$sourceDir`"")
    if ($Entrypoint -match '\.js$') {
        $node = Find-CommandPath "node.exe"
        if ([string]::IsNullOrEmpty($node)) { Die "Node.js is required for the $CommandName shim; install Node.js or use -RuntimeOnly" }
        $lines.Add("`"node`" `"$entryWindows`" %*")
    } else {
        $bash = Find-GitBash
        if ([string]::IsNullOrEmpty($bash)) {
            Die "Git Bash is required for the $CommandName shim; install Git for Windows or use -RuntimeOnly"
        }
        $bashLiteral = ConvertTo-CmdLiteral $bash
        $entryPosix = $sourceDirFull.Replace('\', '/') + "/" + $Entrypoint
        $lines.Add("`"$bashLiteral`" `"$entryPosix`" %*")
    }
    $lines.Add("exit /b %ERRORLEVEL%")
    Write-Utf8NoBom $shim (($lines -join "`r`n") + "`r`n")
}

function Get-CatalogRows {
    $rows = @'
core|kujo|none|||
core|kennel|kujo|kennel.kujo|kennel|interpreter
core|spec|shell|scripts/spec|spec|
core|eval|kujo|main.kujo|eval|
core|scout|kujo|scout.kujo|scout|
core|scent|kujo|scent.kujo|scent|
core|packwrite|shell|bin/packwrite|packwrite|
core|runledger|shell|bin/runledger|runledger|
core|casefile|kujo|casefile.kujo|casefile|
core|patchbrief|kujo|patchbrief.kujo|patchbrief|
core|changebucket|shell|bin/changebucket|changebucket|
core|muzzle|kujo|muzzle.kujo|muzzle|
core|mcp|none|||
operating|kujo-skills|none|||
operating|kujo-agents|none|||
operating|kujo-workflows|none|||
ai|ai-sdk|none|||
ai|agents-sdk|none|||
ai|dispatch|kujo|dispatch.kujo|dispatch|
ai|watchdog|kujo|watchdog.kujo|watchdog|
ai|mcp|kujo|mcp.kujo|mcp|
ai|rag|kujo|main.kujo|rag|
ai|relay|shell|bin/relay|relay|
agent|ai-sdk|none|||
agent|agents-sdk|none|||
agent|eval|kujo|main.kujo|eval|
agent|runledger|shell|bin/runledger|runledger|
agent|kujo-skills|none|||
agent|kujo-agents|none|||
agent|kujo-workflows|none|||
agent|dispatch|kujo|dispatch.kujo|dispatch|
agent|watchdog|kujo|watchdog.kujo|watchdog|
agent|mcp|kujo|mcp.kujo|mcp|
agent|rag|kujo|main.kujo|rag|
agent|relay|shell|bin/relay|relay|
agent|workcell|shell|bin/workcell|workcell|
quality|concord|kujo|concord.kujo|concord|
quality|shipcheck|kujo|shipcheck.kujo|shipcheck|
quality|fence|shell|fence.sh|fence|
quality|redact|kujo|redact.kujo|redact|
quality|lens|shell|lens|lens|
quality|tribunal|shell|bin/tribunal|tribunal|
quality|workcell|shell|bin/workcell|workcell|
quality|howl|shell|bin/howl|howl|
showcases|ssg|none|||
showcases|cms|none|||
showcases|crud-api|none|||
showcases|ai-chat|none|||
showcases|intake|shell|bin/intake.js|intake|
showcases|site-kit|none|||
'@
    $result = New-Object 'System.Collections.Generic.List[object]'
    foreach ($line in ($rows -split "`n")) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        $parts = $line.TrimEnd("`r").Split('|')
        $result.Add([pscustomobject]@{
            Group = $parts[0]
            Repo = $parts[1]
            Kind = $parts[2]
            Entrypoint = $parts[3]
            Command = $parts[4]
            Mode = $parts[5]
        })
    }
    return $result.ToArray()
}

function Test-RowSelected($Row) {
    if ($Script:InstallPackage) {
        return ($Script:InstallPackage -eq "dispatch") -and
            ($Row.Repo -in @("ai-sdk", "agents-sdk", "dispatch"))
    }
    return ($Row.Group -in $Script:SelectedGroups)
}

function Install-Entry($Row) {
    if (-not (Test-RowSelected $Row)) { return }
    if ($Row.Repo -eq "kujo") { return }
    Fetch-Repo $Row.Repo
    switch ($Row.Kind) {
        "kujo" { Make-KujoShim $Row.Command $Row.Repo $Row.Entrypoint $Row.Mode }
        "shell" { Make-ShellShim $Row.Command $Row.Repo $Row.Entrypoint }
        "none" { Log "$($Row.Repo) source installed (library/content repo; no command shim)" }
        default { Die "unknown catalog entry kind: $($Row.Kind)" }
    }
}

function Assert-RequiredDependencies {
    # Validate required local tools before downloading or modifying any existing installation.
    if ($Script:DryRunFlag) { return }
    if ($Script:InstallSource) {
        if ([string]::IsNullOrEmpty((Find-CommandPath "cargo"))) {
            Die "required command not found: cargo (Windows source builds require the Rust MSVC toolchain, Visual Studio C++ Build Tools, and Perl such as Strawberry Perl for vendored OpenSSL)"
        }
    }
    if ($Script:RuntimeOnlyFlag) { return }

    $bashShims = New-Object 'System.Collections.Generic.List[string]'
    $nodeShims = New-Object 'System.Collections.Generic.List[string]'
    $npmDepRepos = New-Object 'System.Collections.Generic.List[string]'
    foreach ($row in (Get-CatalogRows)) {
        if (-not (Test-RowSelected $row)) { continue }
        if ($row.Repo -eq "kujo") { continue }
        if ($row.Kind -eq "shell") {
            if ($row.Entrypoint -match '\.js$') {
                if (-not $nodeShims.Contains($row.Command)) { $nodeShims.Add($row.Command) }
            } else {
                if (-not $bashShims.Contains($row.Command)) { $bashShims.Add($row.Command) }
            }
        }
        if ($Script:WithDepsFlag -and ($row.Repo -in @("ai-chat", "intake", "site-kit", "crud-api"))) {
            if (-not $npmDepRepos.Contains($row.Repo)) { $npmDepRepos.Add($row.Repo) }
        }
    }
    if ($bashShims.Count -gt 0 -and [string]::IsNullOrEmpty((Find-GitBash))) {
        Die "Git Bash is required for selected shell shims ($($bashShims -join ', ')); install Git for Windows or re-run with -RuntimeOnly (or `$env:KUJO_RUNTIME_ONLY='1') for a Bash-free install"
    }
    if ($nodeShims.Count -gt 0 -and [string]::IsNullOrEmpty((Find-CommandPath "node.exe"))) {
        Die "Node.js is required for selected shims ($($nodeShims -join ', ')); install Node.js or re-run with -RuntimeOnly"
    }
    if ($npmDepRepos.Count -gt 0 -and [string]::IsNullOrEmpty((Find-CommandPath "npm"))) {
        Die "required command not found: npm (needed for -WithDeps on $($npmDepRepos -join ', '))"
    }
}

function Install-OptionalDependencies([string]$Repo) {
    if (-not $Script:WithDepsFlag) { return }
    # Match install.sh allowlist: only showcase repos with Node dependencies.
    if ($Repo -notin @("ai-chat", "intake", "site-kit", "crud-api")) { return }
    if ($Script:DryRunFlag) { Log "would install optional dependencies for $Repo"; return }
    $sourceDir = Get-RepoDir $Repo
    $npm = Find-CommandPath "npm"
    if ([string]::IsNullOrEmpty($npm)) { Die "required command not found: npm" }
    $target = $sourceDir
    if ($Repo -eq "crud-api") { $target = Join-Path $sourceDir "frontend" }
    $lockFile = Join-Path $target "package-lock.json"
    Push-Location $target
    try {
        if (Test-Path -LiteralPath $lockFile -PathType Leaf) { & npm ci } else { & npm install }
        if ($LASTEXITCODE -ne 0) { Die "optional dependency installation failed for $Repo" }
    } finally {
        Pop-Location
    }
}

function Write-InstallRecord {
    $record = Join-Path $Script:PrefixPath "install.json"
    if ($Script:DryRunFlag) { Log "would write $record"; return }
    $repoRefs = [ordered]@{}
    foreach ($key in $Script:RepoRefOverrides.Keys) { $repoRefs[$key] = $Script:RepoRefOverrides[$key] }
    $payload = [ordered]@{
        installer_version = $Script:InstallerVersion
        ref = $Script:SelectedRef
        prefix = $Script:PrefixPath
        bin_dir = $Script:BinPath
        groups = @($Script:SelectedGroups)
        package = $Script:InstallPackage
        release_manifest = $Script:ReleaseManifest
        repo_refs = $repoRefs
        kujo_source_kind = $Script:KujoSourceKind
        with_deps = [bool]$Script:WithDepsFlag
    }
    $json = $payload | ConvertTo-Json -Depth 4
    Write-Utf8NoBom $record ($json + "`n")
}

function Test-PathListed([string]$PathValue, [string]$Candidate) {
    if ([string]::IsNullOrWhiteSpace($PathValue)) { return $false }
    $normalizedTarget = $Candidate.TrimEnd([char[]]@('\', '/'))
    foreach ($entry in ($PathValue -split ';')) {
        $normalized = $entry.Trim().Trim('"').TrimEnd([char[]]@('\', '/'))
        if ($normalized -ieq $normalizedTarget) { return $true }
    }
    return $false
}

function Update-UserPath {
    if ($Script:NoModifyPathFlag) { return }
    $target = [IO.Path]::GetFullPath($Script:BinPath).TrimEnd([char[]]@('\', '/'))
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not (Test-PathListed $userPath $target)) {
        $newUserPath = if ([string]::IsNullOrWhiteSpace($userPath)) { $target } else { $userPath.TrimEnd(';') + ";" + $target }
        [Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")
        Log "added $target to User PATH"
    }
    if (-not (Test-PathListed $env:Path $target)) {
        $currentPath = if ($null -eq $env:Path) { "" } else { $env:Path }
        $env:Path = if ([string]::IsNullOrWhiteSpace($currentPath)) { $target } else { $currentPath.TrimEnd(';') + ";" + $target }
    }
}

function Resolve-Options {
    if ($Help) { Show-Usage; return $false }
    if ($List) { Show-Catalog; return $false }

    $Script:RuntimeOnlyFlag = $RuntimeOnly -or ($env:KUJO_RUNTIME_ONLY -eq "1")
    $Script:DryRunFlag = [bool]$DryRun
    $Script:InstallSource = [bool]$Source
    $Script:WithDepsFlag = [bool]$WithDeps
    $Script:NoModifyPathFlag = $NoModifyPath -or ($env:KUJO_NO_MODIFY_PATH -eq "1")
    if ($Version) { $Script:ReleaseVersion = $Version }

    $prefixValue = if ($Prefix) { $Prefix } else { Get-EnvValue "KUJO_INSTALL_ROOT" (Join-Path $HOME ".kujo") }
    $Script:PrefixPath = [IO.Path]::GetFullPath($prefixValue)
    $binValue = if ($BinDir) { $BinDir } elseif ($env:KUJO_BIN_DIR) { $env:KUJO_BIN_DIR } else { Join-Path $Script:PrefixPath "bin" }
    $Script:BinPath = [IO.Path]::GetFullPath($binValue)

    if ($Ref) {
        if (-not (Test-ValidRef $Ref)) { Die "invalid ref: $Ref" }
        $Script:SelectedRef = $Ref
    }
    foreach ($assignment in $RepoRef) { Set-RepoRef $assignment }
    if ($ReleaseManifest) {
        $Script:ReleaseManifest = $ReleaseManifest
        Load-ReleaseManifest $ReleaseManifest
    }

    if ($Package) {
        if ($Core -or $All -or $Group.Count -gt 0) {
            Die "-Package cannot be combined with profile selection"
        }
        if ($Package -ne "dispatch") { Die "unknown package: $Package" }
        $Script:InstallPackage = $Package
        $Script:SelectedGroups = @()
    } else {
        if ($Core) { $Script:SelectedGroups = @("core", "operating"); $Script:GroupExplicit = $true }
        if ($All) { $Script:SelectedGroups = @("core", "ai", "quality", "showcases", "operating"); $Script:GroupExplicit = $true }
        foreach ($groupName in $Group) {
            if ($groupName -notin @("core", "agent", "ai", "quality", "showcases", "operating")) {
                Die "unknown group: $groupName"
            }
            if ($groupName -notin $Script:SelectedGroups) { $Script:SelectedGroups += $groupName }
            $Script:GroupExplicit = $true
        }
    }
    Require-PackagePins
    return $true
}

function Show-Summary {
    $profiles = if ($Script:RuntimeOnlyFlag) { "runtime-only" } elseif ($Script:SelectedGroups.Count -gt 0) { $Script:SelectedGroups -join " " } else { "none" }
    $packageLabel = if ($Script:InstallPackage) { $Script:InstallPackage } else { "none" }
    @"

Kujo ecosystem installation complete.
  Root:     $($Script:PrefixPath)
  Commands: $($Script:BinPath)
  Profiles: $profiles
  Package:  $packageLabel
  Ref:      $($Script:SelectedRef)

If $($Script:BinPath) is not already on PATH, run:
  `$env:Path = "$($Script:BinPath);`$env:Path"

Point an agent at the ecosystem guide:
  https://github.com/$($Script:Owner)/kujo/blob/main/docs/ECOSYSTEM_INSTALL.md
"@ | Write-Output
}

try {
    if (-not (Resolve-Options)) { return }
    Assert-RequiredDependencies
    Install-Kujo
    if (-not $Script:RuntimeOnlyFlag) {
        $seenEntries = @{}
        $seenDeps = @{}
        foreach ($row in (Get-CatalogRows)) {
            if (-not (Test-RowSelected $row)) { continue }
            if ($row.Repo -eq "kujo") { continue }
            $entryKey = "$($row.Repo)|$($row.Kind)|$($row.Command)"
            if (-not $seenEntries.ContainsKey($entryKey)) {
                $seenEntries[$entryKey] = $true
                Install-Entry $row
            }
            if (-not $seenDeps.ContainsKey($row.Repo)) {
                $seenDeps[$row.Repo] = $true
                Install-OptionalDependencies $row.Repo
            }
        }
    }
    Write-InstallRecord
    if ($Script:DryRunFlag) {
        if (-not $Script:NoModifyPathFlag) {
            $target = [IO.Path]::GetFullPath($Script:BinPath).TrimEnd([char[]]@('\', '/'))
            if (-not (Test-PathListed ([Environment]::GetEnvironmentVariable("Path", "User")) $target)) {
                Log "would add $target to User PATH"
            }
        }
    } else {
        Update-UserPath
        if ($Script:VerifiedVersionOutput.Count -eq 0) {
            $Script:VerifiedVersionOutput = @(Test-KujoExecutable (Join-Path $Script:BinPath "kujo.exe"))
        }
        $Script:VerifiedVersionOutput | ForEach-Object { Log $_ }
    }
    Show-Summary
} finally {
    Cleanup-InstallTemp
    $ProgressPreference = $Script:SavedProgressPreference
}
