# Windows release-manifest and installer contract checks for install.ps1.
# Compatible with Windows PowerShell 5.1 and PowerShell 7+.
# Mirrors tests/install_release_manifest.sh without network access or machine PATH mutation.

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$installerPath = Join-Path $repoRoot "install.ps1"
$powerExe = (Get-Process -Id $PID).Path
if ([string]::IsNullOrWhiteSpace($powerExe)) { $powerExe = "powershell.exe" }
$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
$tempRoot = Join-Path ([IO.Path]::GetTempPath()) ("kujo-installer-ps-test-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tempRoot -Force | Out-Null
$script:TempRoot = $tempRoot

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "install.ps1 contract failed: $Message" }
}

function Assert-Contains([string]$Text, [string]$Needle, [string]$Label) {
    if (-not $Text.Contains($Needle)) {
        throw "install.ps1 contract failed: $Label is missing '$Needle'`n$Text"
    }
}

function Assert-NotContains([string]$Text, [string]$Needle, [string]$Label) {
    if ($Text.Contains($Needle)) {
        throw "install.ps1 contract failed: $Label unexpectedly contains '$Needle'`n$Text"
    }
}

function Quote-ProcessArgument([string]$Value) {
    if ($Value -match '[\s"]') { return '"' + $Value.Replace('"', '\"') + '"' }
    return $Value
}

function Invoke-Installer {
    param(
        [string[]]$InstallerArgs = @(),
        [hashtable]$EnvOverrides = @{}
    )
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $powerExe
    $psi.UseShellExecute = $false
    $psi.RedirectStandardOutput = $true
    $psi.RedirectStandardError = $true
    $psi.CreateNoWindow = $true
    $arguments = New-Object 'System.Collections.Generic.List[string]'
    $arguments.Add("-NoProfile")
    $arguments.Add("-ExecutionPolicy")
    $arguments.Add("Bypass")
    $arguments.Add("-File")
    $arguments.Add((Quote-ProcessArgument $installerPath))
    foreach ($arg in $InstallerArgs) { $arguments.Add((Quote-ProcessArgument $arg)) }
    $psi.Arguments = ($arguments -join " ")

    foreach ($envVar in @(
        "KUJO_RELEASE_VERSION", "KUJO_ECOSYSTEM_REF", "KUJO_RELEASE_BASE_URL",
        "KUJO_INSTALL_ROOT", "KUJO_BIN_DIR", "KUJO_GITHUB_TOKEN",
        "KUJO_NO_MODIFY_PATH", "KUJO_RUNTIME_ONLY", "KUJO_INSTALL_VERSION",
        "KUJO_GITHUB_OWNER"
    )) {
        if ($psi.EnvironmentVariables.ContainsKey($envVar)) {
            $psi.EnvironmentVariables.Remove($envVar)
        }
    }
    $psi.EnvironmentVariables["TEMP"] = (Join-Path $script:TempRoot "tmp")
    $psi.EnvironmentVariables["TMP"] = (Join-Path $script:TempRoot "tmp")
    foreach ($key in $EnvOverrides.Keys) { $psi.EnvironmentVariables[$key] = $EnvOverrides[$key] }

    $process = [System.Diagnostics.Process]::Start($psi)
    $stdoutTask = $process.StandardOutput.ReadToEndAsync()
    $stderrTask = $process.StandardError.ReadToEndAsync()
    $process.WaitForExit()
    $stdout = $stdoutTask.GetAwaiter().GetResult()
    $stderr = $stderrTask.GetAwaiter().GetResult()
    return [pscustomobject]@{
        ExitCode = $process.ExitCode
        Stdout   = $stdout
        Stderr   = $stderr
        Output   = ($stdout + "`n" + $stderr)
    }
}

function Invoke-InstallExpectSuccess([string[]]$InstallerArgs, [hashtable]$EnvOverrides = @{}) {
    $result = Invoke-Installer -InstallerArgs $InstallerArgs -EnvOverrides $EnvOverrides
    Assert-True ($result.ExitCode -eq 0) ("expected exit 0, got $($result.ExitCode): $($result.Output)")
    return $result.Output
}

function Invoke-InstallExpectFailure([string[]]$InstallerArgs, [string]$Needle, [hashtable]$EnvOverrides = @{}) {
    $result = Invoke-Installer -InstallerArgs $InstallerArgs -EnvOverrides $EnvOverrides
    Assert-True ($result.ExitCode -ne 0) ("expected non-zero exit for '$Needle': $($result.Output)")
    # PowerShell 7 can wrap a thrown message across multiple display lines.
    $message = $result.Output -replace '\r?\n\s*\|\s+', ' '
    Assert-Contains $message $Needle "failure output for $($InstallerArgs -join ' ')"
    return $result.Output
}

function Get-FunctionAst([string]$Name) {
    $tokens = $null
    $parseErrors = $null
    $ast = [System.Management.Automation.Language.Parser]::ParseFile($installerPath, [ref]$tokens, [ref]$parseErrors)
    Assert-True ($parseErrors.Count -eq 0) "AST parse produced $($parseErrors.Count) errors"
    $found = $ast.FindAll({
        param($node)
        ($node -is [System.Management.Automation.Language.FunctionDefinitionAst]) -and ($node.Name -eq $Name)
    }, $true)
    Assert-True ($found.Count -eq 1) "expected exactly one function definition for $Name"
    return $found[0]
}

function Import-InstallerFunction([string]$Name) {
    $node = Get-FunctionAst $Name
    $declaration = $node.Extent.Text -replace ("^function\s+" + [regex]::Escape($Name)), ("function script:$Name ")
    Invoke-Expression $declaration
}

try {
    # 1. PowerShell AST parse produces zero errors.
    $tokens = $null
    $parseErrors = $null
    [void][System.Management.Automation.Language.Parser]::ParseFile($installerPath, [ref]$tokens, [ref]$parseErrors)
    Assert-True ($parseErrors.Count -eq 0) "AST parse produced $($parseErrors.Count) errors"

    $defaultPrefix = Join-Path $tempRoot "default"
    $defaultBin = Join-Path $tempRoot "default-bin"
    $commonPrefix = Join-Path $tempRoot "root"
    $commonBin = Join-Path $tempRoot "bin"

    # 2. Help and catalog introspection succeed.
    $helpOutput = Invoke-InstallExpectSuccess @("-Help")
    Assert-Contains $helpOutput "irm https://raw.githubusercontent.com/kujolang/kujo/main/install.ps1 | iex" "-Help"
    $listOutput = Invoke-InstallExpectSuccess @("-List")
    Assert-Contains $listOutput "Kujo ecosystem profiles" "-List"
    Assert-Contains $listOutput "kujo-skills kujo-agents kujo-workflows" "-List catalog"

    # 3. The release-state guard checks ROADMAP.md against tags in a full checkout.
    $cargoToml = [IO.File]::ReadAllText((Join-Path $repoRoot "Cargo.toml"))
    $cargoVersionMatch = [regex]::Match($cargoToml, '(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"')
    Assert-True $cargoVersionMatch.Success "could not parse version from Cargo.toml"
    # Windows CI uses shallow clones, where the published tag may be absent.
    $roadmap = [IO.File]::ReadAllText((Join-Path $repoRoot "ROADMAP.md"))
    $stableMatch = [regex]::Match($roadmap, '(?m)^Stable release: \[(v[0-9]+\.[0-9]+\.[0-9]+)\]')
    Assert-True $stableMatch.Success "could not parse stable version from ROADMAP.md"
    $stableTag = $stableMatch.Groups[1].Value
    $defaultOutput = Invoke-InstallExpectSuccess @("-DryRun", "-NoModifyPath", "-Prefix", $defaultPrefix, "-BinDir", $defaultBin)
    Assert-Contains $defaultOutput "would download and verify Kujo release $stableTag" "default dry run"

    $candidateTag = "v" + $cargoVersionMatch.Groups[1].Value
    $candidateOutput = Invoke-InstallExpectSuccess @("-DryRun", "-NoModifyPath", "-Prefix", $defaultPrefix, "-BinDir", $defaultBin) @{
        KUJO_RELEASE_VERSION = $candidateTag
    }
    Assert-Contains $candidateOutput "would download and verify Kujo release $candidateTag" "candidate dry run"

    # 4. KUJO_RELEASE_VERSION override selects the requested release.
    $overrideOutput = Invoke-InstallExpectSuccess @("-DryRun", "-NoModifyPath", "-Prefix", $defaultPrefix, "-BinDir", $defaultBin) @{
        KUJO_RELEASE_VERSION = "v9.8.7"
    }
    Assert-Contains $overrideOutput "would download and verify Kujo release v9.8.7" "KUJO_RELEASE_VERSION override"

    # 5. Pinned Dispatch manifest selects exactly the four pinned repositories.
    $manifest = Join-Path $tempRoot "dispatch.refs"
    [IO.File]::WriteAllText($manifest, @(
        "# Exact dependency closure for Dispatch."
        "kujo=v1.0.2"
        "ai-sdk=849dbbbba7a734938320dd9569d1ed7aa6240298"
        "agents-sdk=d3904d348754b492bda298b6c30f49c1eb24b7ea"
        "dispatch=v1.1.0"
    ) -join "`n", $utf8NoBom)
    $pinnedOutput = Invoke-InstallExpectSuccess @(
        "-DryRun", "-Source", "-Package", "dispatch", "-ReleaseManifest", $manifest,
        "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    )
    foreach ($expected in @(
        "would build Kujo from source at ref v1.0.2",
        "would download kujolang/ai-sdk at 849dbbbba7a734938320dd9569d1ed7aa6240298",
        "would download kujolang/agents-sdk at d3904d348754b492bda298b6c30f49c1eb24b7ea",
        "would download kujolang/dispatch at v1.1.0"
    )) {
        Assert-Contains $pinnedOutput $expected "pinned Dispatch output"
    }
    Assert-NotContains $pinnedOutput "kujolang/watchdog" "pinned Dispatch output"
    $selectedRepos = @($pinnedOutput -split "`n" |
        ForEach-Object {
            $match = [regex]::Match($_, 'would download kujolang/([A-Za-z0-9._-]+)')
            if ($match.Success) { $match.Groups[1].Value }
            elseif ($_.Contains("would build Kujo from source at ref")) { "kujo" }
        } | Sort-Object -Unique)
    Assert-True (($selectedRepos -join ",") -eq "agents-sdk,ai-sdk,dispatch,kujo") "expected exactly the 4 pinned repos, got $($selectedRepos -join ',')"

    # 6. Missing required Dispatch pin fails.
    $missingManifest = Join-Path $tempRoot "missing.refs"
    [IO.File]::WriteAllText($missingManifest, @(
        "kujo=v1.0.2", "ai-sdk=abc12345", "agents-sdk=def67890"
    ) -join "`n", $utf8NoBom)
    Invoke-InstallExpectFailure @(
        "-DryRun", "-Source", "-Package", "dispatch", "-ReleaseManifest", $missingManifest,
        "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    ) "missing required repository pin: dispatch" | Out-Null

    # 7. Duplicate repository pin fails.
    $duplicateManifest = Join-Path $tempRoot "duplicate.refs"
    [IO.File]::WriteAllText($duplicateManifest, @("kujo=v1.0.2", "kujo=v1.0.1") -join "`n", $utf8NoBom)
    Invoke-InstallExpectFailure @(
        "-DryRun", "-Source", "-Package", "dispatch", "-ReleaseManifest", $duplicateManifest,
        "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    ) "duplicate repository ref override: kujo" | Out-Null

    # 8. Insecure remote manifest URL fails.
    Invoke-InstallExpectFailure @(
        "-DryRun", "-Source", "-Package", "dispatch", "-ReleaseManifest", "http://example.invalid/refs",
        "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    ) "release manifests must use HTTPS" | Out-Null

    # 9. -Package cannot be combined with profile selectors.
    foreach ($profileArgs in @(@("-Core"), @("-Group", "ai"), @("-All"))) {
        $installArgs = @("-DryRun", "-Package", "dispatch") + $profileArgs + @("-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin)
        Invoke-InstallExpectFailure $installArgs "-Package cannot be combined with profile selection" | Out-Null
    }

    # 9b. -WithDeps matches install.sh allowlist (ai-chat, intake, site-kit, crud-api)
    # and skips unselected repositories.
    $withDepsCore = Invoke-InstallExpectSuccess @(
        "-DryRun", "-WithDeps", "-Core", "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    )
    Assert-NotContains $withDepsCore "would install optional dependencies for" "-WithDeps -Core"

    $withDepsDispatch = Invoke-InstallExpectSuccess @(
        "-DryRun", "-WithDeps", "-Source", "-Package", "dispatch", "-ReleaseManifest", $manifest,
        "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    )
    Assert-NotContains $withDepsDispatch "would install optional dependencies for" "-WithDeps -Package dispatch"

    $withDepsShowcases = Invoke-InstallExpectSuccess @(
        "-DryRun", "-WithDeps", "-Group", "showcases", "-NoModifyPath", "-Prefix", $commonPrefix, "-BinDir", $commonBin
    )
    $depRepos = @($withDepsShowcases -split "`n" |
        ForEach-Object {
            $match = [regex]::Match($_, 'would install optional dependencies for ([A-Za-z0-9._-]+)')
            if ($match.Success) { $match.Groups[1].Value }
        } | Sort-Object -Unique)
    Assert-True (($depRepos -join ",") -eq "ai-chat,crud-api,intake,site-kit") "expected exact WithDeps allowlist, got $($depRepos -join ',')"

    # 10. Offline failure/recovery checks using the real installer functions via AST import.
    # Download-File is shadowed in this test scope only; install.ps1 is untouched.
    $script:MockDownloadMode = "bad-checksum"
    $script:MockSourceZip = ""
    function Download-File([string]$Url, [string]$OutFile, [switch]$AllowFailure) {
        if ($script:MockDownloadMode -eq "bad-checksum") {
            if ($Url -like "*.zip.sha256") {
                [IO.File]::WriteAllText($OutFile, ('0' * 64) + "  kujo.zip`n")
                return $true
            }
            if ($Url -like "*.zip") {
                [IO.File]::WriteAllText($OutFile, "fixture-archive")
                return $true
            }
        } elseif ($script:MockDownloadMode -eq "modules") {
            if ($Url -like "*/modules/*.kujo") {
                [IO.File]::WriteAllText($OutFile, "// fixture module`n", $utf8NoBom)
                return $true
            }
        } elseif ($script:MockDownloadMode -eq "source-zip") {
            if ($Url -like "https://codeload.github.com/*/kujo/zip/*") {
                Copy-Item -LiteralPath $script:MockSourceZip -Destination $OutFile -Force
                return $true
            }
        }
        if ($AllowFailure) { return $false }
        throw "unexpected mock download: $Url"
    }

    foreach ($name in @(
        "Get-EnvValue", "Die", "Log", "Cleanup-InstallTemp", "New-InstallTempDir",
        "Write-Utf8NoBom", "Get-UniqueBackupPath", "Get-RepoDir", "Get-RepoRef",
        "Get-CodeloadUrl", "Get-RepoInstallKind", "Get-WindowsTarget", "Verify-Sha256",
        "Expand-ZipArchive", "Test-KujoExecutable", "Publish-KujoBinary",
        "Install-Kujo", "Install-KujoFromRelease", "Install-KujoFromSource", "Fetch-KujoModules", "Fetch-Repo",
        "Get-CatalogRows", "Test-RowSelected", "Find-CommandPath", "Find-GitBash",
        "Assert-RequiredDependencies"
    )) {
        Import-InstallerFunction $name
    }

    $script:Utf8NoBom = $utf8NoBom
    $script:Owner = "kujolang"
    $script:SelectedRef = "main"
    $script:RepoRefOverrides = [ordered]@{}
    $script:DryRunFlag = $false
    $script:KujoSourceKind = "none"
    $script:ReleaseBaseUrl = "https://example.invalid/releases"
    $script:ReleaseVersion = "v1.11.0"
    $script:InstallTempPaths = New-Object 'System.Collections.Generic.List[string]'
    $isolatedTemp = Join-Path $tempRoot "isolated-tmp"
    New-Item -ItemType Directory -Path $isolatedTemp -Force | Out-Null
    $existingBin = Join-Path $tempRoot "existing-bin"
    New-Item -ItemType Directory -Path $existingBin -Force | Out-Null
    $script:BinPath = $existingBin
    $existingExe = Join-Path $existingBin "kujo.exe"
    [IO.File]::WriteAllText($existingExe, "existing executable", $utf8NoBom)

    $savedTemp = $env:TEMP
    $savedTmp = $env:TMP
    $savedVerifier = (Get-Item -Path function:script:Test-KujoExecutable).ScriptBlock
    try {
        $env:TEMP = $isolatedTemp
        $env:TMP = $isolatedTemp

        $checksumFailed = $false
        try {
            Install-KujoFromRelease "v1.11.0" $false | Out-Null
        } catch {
            $checksumFailed = $true
            Assert-Contains $_.Exception.Message "checksum mismatch for Kujo release artifact" "checksum failure"
        } finally {
            Cleanup-InstallTemp
        }
        Assert-True $checksumFailed "checksum mismatch did not fail the release install"
        Assert-True ([IO.File]::ReadAllText($existingExe).Trim() -eq "existing executable") "existing kujo.exe was overwritten after checksum failure"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter ".kujo-stage-*").Count -eq 0) "staging directories remained after checksum failure"
        Assert-True (@(Get-ChildItem -LiteralPath $isolatedTemp -Force).Count -eq 0) "temp directories remained after checksum failure"

        # Failed publish (unreadable/fixture source) must preserve the existing binary and clean its stage dir.
        $publishFailed = $false
        try {
            Publish-KujoBinary (Join-Path $tempRoot "missing-source.exe") | Out-Null
        } catch {
            $publishFailed = $true
        } finally {
            Cleanup-InstallTemp
        }
        Assert-True $publishFailed "publishing a missing source unexpectedly succeeded"
        Assert-True ([IO.File]::ReadAllText($existingExe).Trim() -eq "existing executable") "existing kujo.exe was lost after a failed publish"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter ".kujo-stage-*").Count -eq 0) "staging directories remained after failed publish"

        # Pre-swap verification failure: candidate fails verification on the staged path;
        # existing kujo.exe must remain untouched.
        $candidateExe = Join-Path $tempRoot "candidate.exe"
        [IO.File]::WriteAllText($candidateExe, "broken candidate", $utf8NoBom)
        function script:Test-KujoExecutable([string]$ExecutablePath) {
            Die "simulated verification failure at $ExecutablePath"
        }
        $preSwapFailed = $false
        try {
            Publish-KujoBinary $candidateExe | Out-Null
        } catch {
            $preSwapFailed = $true
            Assert-Contains $_.Exception.Message "simulated verification failure" "pre-swap verification failure"
        } finally {
            Cleanup-InstallTemp
        }
        Assert-True $preSwapFailed "pre-swap verification failure unexpectedly succeeded"
        Assert-True ([IO.File]::ReadAllText($existingExe).Trim() -eq "existing executable") "existing kujo.exe changed after pre-swap verification failure"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter ".kujo-stage-*").Count -eq 0) "staging directories remained after pre-swap failure"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter "kujo.exe.previous*").Count -eq 0) "backup files remained after pre-swap failure"

        # Post-swap rollback regression: staged check succeeds, replacement is swapped into
        # $existingExe, then final verification fails -> existing executable must be restored.
        [IO.File]::WriteAllText($candidateExe, "bad upgraded executable", $utf8NoBom)
        function script:Test-KujoExecutable([string]$ExecutablePath) {
            if ($ExecutablePath -ieq $existingExe) {
                Die "simulated post-swap verification failure"
            }
            return @("kujo 1.11.0")
        }
        $rollbackFailed = $false
        try {
            Publish-KujoBinary $candidateExe | Out-Null
        } catch {
            $rollbackFailed = $true
            Assert-Contains $_.Exception.Message "simulated post-swap verification failure" "post-swap rollback failure"
        } finally {
            Cleanup-InstallTemp
        }
        Assert-True $rollbackFailed "post-swap verification failure unexpectedly succeeded"
        Assert-True ([IO.File]::ReadAllText($existingExe).Trim() -eq "existing executable") "existing kujo.exe was not rolled back after failed upgrade verification"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter ".kujo-stage-*").Count -eq 0) "staging directories remained after rollback"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter "kujo.exe.previous*").Count -eq 0) "backup files remained after rollback"

        # Successful publish replaces the binary, returns version output, and cleans stage/backup files.
        [IO.File]::WriteAllText($candidateExe, "candidate executable", $utf8NoBom)
        function script:Test-KujoExecutable([string]$ExecutablePath) {
            return @("kujo 1.11.0")
        }
        $publishedVersion = @(Publish-KujoBinary $candidateExe)
        Assert-True (($publishedVersion -join " ") -eq "kujo 1.11.0") "publish did not return verified version output"
        Assert-True ([IO.File]::ReadAllText($existingExe).Trim() -eq "candidate executable") "publish did not replace kujo.exe"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter ".kujo-stage-*").Count -eq 0) "staging directories remained after successful publish"
        Assert-True (@(Get-ChildItem -LiteralPath $existingBin -Force -Filter "kujo.exe.previous*").Count -eq 0) "backup files remained after successful publish"

        # 10b. Default binary install (lightweight modules) followed by -Source on the same prefix.
        $sharedPrefix = Join-Path $tempRoot "shared-prefix"
        $script:PrefixPath = $sharedPrefix
        $script:MockDownloadMode = "modules"
        Fetch-KujoModules
        Cleanup-InstallTemp
        $kujoRepoDir = Join-Path $sharedPrefix "sources\kujo"
        Assert-True (Test-Path -LiteralPath (Join-Path $kujoRepoDir "modules\cli.kujo") -PathType Leaf) "lightweight install did not write modules/cli.kujo"
        Assert-True ((Get-RepoInstallKind $kujoRepoDir) -ceq "modules") "lightweight install did not mark .kujo-install-kind as modules"
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $kujoRepoDir "Cargo.toml"))) "lightweight install unexpectedly created Cargo.toml"

        # Build a mock full kujo source zip and invoke Fetch-Repo "kujo" (-Source path) at the same prefix and ref.
        $mockSrcTree = Join-Path $tempRoot "mock-src\kujo-main"
        New-Item -ItemType Directory -Path (Join-Path $mockSrcTree "modules") -Force | Out-Null
        [IO.File]::WriteAllText((Join-Path $mockSrcTree "Cargo.toml"), "[package]`nname = `"kujolang`"`n", $utf8NoBom)
        [IO.File]::WriteAllText((Join-Path $mockSrcTree "modules\cli.kujo"), "// full source cli module`n", $utf8NoBom)
        $mockZipPath = Join-Path $tempRoot "kujo-source.zip"
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [System.IO.Compression.ZipFile]::CreateFromDirectory((Join-Path $tempRoot "mock-src"), $mockZipPath)
        $script:MockSourceZip = $mockZipPath
        $script:MockDownloadMode = "source-zip"

        Fetch-Repo "kujo"
        Cleanup-InstallTemp
        Assert-True (Test-Path -LiteralPath (Join-Path $kujoRepoDir "Cargo.toml") -PathType Leaf) "-Source after default binary install did not fetch full source checkout (missing Cargo.toml)"
        Assert-True ((Get-RepoInstallKind $kujoRepoDir) -ceq "source") "-Source did not mark .kujo-install-kind as source"

        # A subsequent lightweight module install at the same ref must preserve the full source checkout.
        $script:MockDownloadMode = "bad-checksum"
        Fetch-KujoModules
        Cleanup-InstallTemp
        Assert-True (Test-Path -LiteralPath (Join-Path $kujoRepoDir "Cargo.toml") -PathType Leaf) "Fetch-KujoModules clobbered an existing full source checkout"
        Assert-True ((Get-RepoInstallKind $kujoRepoDir) -ceq "source") "Fetch-KujoModules downgraded .kujo-install-kind from source"

        # 10c. Preflight dependency checks run before modifying an existing installation.
        $savedFindBash = (Get-Item -Path function:script:Find-GitBash).ScriptBlock
        $savedFindCmd = (Get-Item -Path function:script:Find-CommandPath).ScriptBlock
        try {
            $script:DryRunFlag = $false
            $script:InstallPackage = ""
            $script:SelectedGroups = @("core", "operating")
            $script:RuntimeOnlyFlag = $false
            $script:InstallSource = $false
            $script:WithDepsFlag = $false
            function script:Find-GitBash { return "" }
            function script:Find-CommandPath([string]$Name) { return "" }

            # Default ecosystem install fails preflight when Git Bash is missing.
            $missingBashFailed = $false
            try {
                Assert-RequiredDependencies
            } catch {
                $missingBashFailed = $true
                Assert-Contains $_.Exception.Message "Git Bash is required for selected shell shims" "missing Git Bash preflight"
                Assert-Contains $_.Exception.Message "-RuntimeOnly" "missing Git Bash runtime-only hint"
            }
            Assert-True $missingBashFailed "default ecosystem preflight unexpectedly passed without Git Bash"

            # -RuntimeOnly succeeds preflight even with no Git Bash, Node, npm, or cargo.
            $script:RuntimeOnlyFlag = $true
            Assert-RequiredDependencies

            # A missing non-main release can trigger a source build without -Source.
            # The mock offers a source zip but no release binary for the new ref.
            $script:SelectedRef = "fallback-test"
            $script:ReleaseBaseUrl = ""
            $script:MockDownloadMode = "source-zip"
            $refMarker = Join-Path $kujoRepoDir ".kujo-install-ref"
            $originalRef = [IO.File]::ReadAllText($refMarker)
            $fallbackFailed = $false
            try {
                Install-Kujo
            } catch {
                Assert-Contains $_.Exception.Message "required command not found: cargo" "automatic source fallback"
                $fallbackFailed = $true
            } finally {
                Cleanup-InstallTemp
            }
            Assert-True $fallbackFailed "automatic source fallback succeeded without cargo"
            Assert-True ([IO.File]::ReadAllText($refMarker) -ceq $originalRef) "fallback replaced installed sources before checking cargo"

            # -Source requires cargo even with -RuntimeOnly.
            $script:InstallSource = $true
            $missingCargoFailed = $false
            try {
                Assert-RequiredDependencies
            } catch {
                $missingCargoFailed = $true
                Assert-Contains $_.Exception.Message "required command not found: cargo" "missing cargo preflight"
            }
            Assert-True $missingCargoFailed "-Source preflight unexpectedly passed without cargo"

            # Showcases profile requires Node.js for intake.js shim.
            $script:InstallSource = $false
            $script:RuntimeOnlyFlag = $false
            $script:SelectedGroups = @("showcases")
            function script:Find-GitBash { return "C:\Git\bin\bash.exe" }
            $missingNodeFailed = $false
            try {
                Assert-RequiredDependencies
            } catch {
                $missingNodeFailed = $true
                Assert-Contains $_.Exception.Message "Node.js is required for selected shims (intake)" "missing node preflight"
            }
            Assert-True $missingNodeFailed "showcases preflight unexpectedly passed without node.exe"

            # -WithDeps on showcases requires npm.
            $script:WithDepsFlag = $true
            function script:Find-CommandPath([string]$Name) {
                if ($Name -eq "node.exe") { return "C:\Node\node.exe" }
                return ""
            }
            $missingNpmFailed = $false
            try {
                Assert-RequiredDependencies
            } catch {
                $missingNpmFailed = $true
                Assert-Contains $_.Exception.Message "required command not found: npm" "missing npm preflight"
            }
            Assert-True $missingNpmFailed "-WithDeps showcases preflight unexpectedly passed without npm"
        } finally {
            Set-Item -Path function:script:Find-GitBash -Value $savedFindBash
            Set-Item -Path function:script:Find-CommandPath -Value $savedFindCmd
        }

        # End-to-end preflight check: running install.ps1 with missing Git Bash must abort
        # before touching an existing kujo.exe, install.json, or sources directory.
        $preflightPrefix = Join-Path $tempRoot "preflight-root"
        $preflightBin = Join-Path $tempRoot "preflight-bin"
        New-Item -ItemType Directory -Path $preflightPrefix -Force | Out-Null
        New-Item -ItemType Directory -Path $preflightBin -Force | Out-Null
        $preflightExe = Join-Path $preflightBin "kujo.exe"
        $preflightReceipt = Join-Path $preflightPrefix "install.json"
        [IO.File]::WriteAllText($preflightExe, "existing preflight executable", $utf8NoBom)
        [IO.File]::WriteAllText($preflightReceipt, '{"existing":true}', $utf8NoBom)

        $noBashInstaller = [IO.File]::ReadAllText($installerPath).Replace(
            "function Find-GitBash {",
            "function Find-GitBash { return `"`" } # shadowed`nfunction Find-GitBash-Unused {"
        )
        $noBashScriptPath = Join-Path $tempRoot "install-no-bash.ps1"
        [IO.File]::WriteAllText($noBashScriptPath, $noBashInstaller, $utf8NoBom)
        $psi = New-Object System.Diagnostics.ProcessStartInfo
        $psi.FileName = $powerExe
        $psi.UseShellExecute = $false
        $psi.RedirectStandardOutput = $true
        $psi.RedirectStandardError = $true
        $psi.CreateNoWindow = $true
        $psi.Arguments = "-NoProfile -ExecutionPolicy Bypass -File " + (Quote-ProcessArgument $noBashScriptPath) +
            " -NoModifyPath -Prefix " + (Quote-ProcessArgument $preflightPrefix) +
            " -BinDir " + (Quote-ProcessArgument $preflightBin)
        $proc = [System.Diagnostics.Process]::Start($psi)
        $pfOut = $proc.StandardOutput.ReadToEnd() + "`n" + $proc.StandardError.ReadToEnd()
        $proc.WaitForExit()
        Assert-True ($proc.ExitCode -ne 0) "missing-Git-Bash install unexpectedly succeeded: $pfOut"
        Assert-Contains $pfOut "Git Bash is required for selected shell shims" "end-to-end preflight error"
        Assert-True ([IO.File]::ReadAllText($preflightExe) -eq "existing preflight executable") "preflight failure modified existing kujo.exe"
        Assert-True ([IO.File]::ReadAllText($preflightReceipt) -eq '{"existing":true}') "preflight failure modified existing install.json"
        Assert-True (-not (Test-Path -LiteralPath (Join-Path $preflightPrefix "sources"))) "preflight failure created sources directory"
    } finally {
        Set-Item -Path function:script:Test-KujoExecutable -Value $savedVerifier
        $env:TEMP = $savedTemp
        $env:TMP = $savedTmp
    }

    # 11. Idempotent User PATH helper tested in isolation (no real User PATH mutation).
    Import-InstallerFunction "Test-PathListed"
    $pathAst = Get-FunctionAst "Update-UserPath"
    $pathText = $pathAst.Extent.Text
    $getCall = '[Environment]::GetEnvironmentVariable("Path", "User")'
    $setCall = '[Environment]::SetEnvironmentVariable("Path", $newUserPath, "User")'
    Assert-Contains $pathText $getCall "Update-UserPath registry read"
    Assert-Contains $pathText $setCall "Update-UserPath registry write"
    $pathMockText = $pathText.Replace($getCall, '$script:MockUserPath').Replace($setCall, '$script:MockUserPath = $newUserPath')
    Invoke-Expression $pathMockText

    $script:NoModifyPathFlag = $false
    $script:BinPath = Join-Path $tempRoot "path-bin"
    $targetPath = [IO.Path]::GetFullPath($script:BinPath).TrimEnd([char[]]@('\', '/'))
    $savedProcessPath = $env:Path
    $savedLog = (Get-Item -Path function:Log).ScriptBlock
    function script:Log([string]$Message) { }
    try {
        $pathCases = @(
            @{ Name = "empty"; Initial = "" },
            @{ Name = "trailing-semicolon"; Initial = ($targetPath + ";") },
            @{ Name = "trailing-backslash"; Initial = ($targetPath + "\;C:\Other;") },
            @{ Name = "case-insensitive"; Initial = ($targetPath.ToUpperInvariant() + ";C:\Other") },
            @{ Name = "quoted"; Initial = ('"' + $targetPath + '\";C:\Other') },
            @{ Name = "other-entry"; Initial = ("C:\Other;") }
        )
        foreach ($case in $pathCases) {
            $script:MockUserPath = $case.Initial
            Update-UserPath
            $firstWrite = $script:MockUserPath
            Update-UserPath
            $secondWrite = $script:MockUserPath
            Assert-True ($firstWrite -eq $secondWrite) "User PATH changed on the second Update-UserPath call ($($case.Name))"
            $needle = [regex]::Escape($targetPath.TrimEnd([char[]]@('\', '/')))
            $occurrences = [regex]::Matches($secondWrite, $needle, [System.Text.RegularExpressions.RegexOptions]::IgnoreCase).Count
            Assert-True ($occurrences -eq 1) "User PATH has $occurrences copies of $targetPath ($($case.Name))"
        }
        $script:MockUserPath = "C:\Other"
        $script:NoModifyPathFlag = $true
        Update-UserPath
        Assert-True ($script:MockUserPath -eq "C:\Other") "-NoModifyPath altered User PATH"
    } finally {
        Set-Item -Path function:script:Log -Value $savedLog
        $env:Path = $savedProcessPath
    }

    # 12. irm | iex safety: neither normal completion nor errors close the caller's host.
    $installerSource = [IO.File]::ReadAllText($installerPath)
    $topLevelExit = [regex]::Matches($installerSource, '(?m)^\s*exit\s+\d?')
    Assert-True ($topLevelExit.Count -eq 0) "install.ps1 contains a top-level PowerShell exit statement that would close an iex caller"
    $dryRunSource = $installerSource.Replace("[switch]`$DryRun", "[switch]`$DryRun = `$true")
    Assert-True ($dryRunSource -ne $installerSource) "could not prepare in-memory dry-run iex fixture"
    $savedBaseUrl = $env:KUJO_RELEASE_BASE_URL
    $savedRoot = $env:KUJO_INSTALL_ROOT
    $savedNoModify = $env:KUJO_NO_MODIFY_PATH
    try {
        $env:KUJO_INSTALL_ROOT = Join-Path $tempRoot "iex-root"
        $env:KUJO_NO_MODIFY_PATH = "1"
        Remove-Item Env:KUJO_RELEASE_BASE_URL -ErrorAction SilentlyContinue
        $iexOutput = ($dryRunSource | Invoke-Expression | Out-String)
        Assert-Contains $iexOutput "would download and verify Kujo release" "iex dry-run"
        Assert-True $true "iex normal completion returned to the caller"

        # Inject a Die call into the in-memory copy so the real Die function is
        # exercised under iex without network I/O or changes to install.ps1.
        $faultSource = $dryRunSource.Replace(
            '$Script:SelectedRef = $Script:DefaultRef',
            '$Script:SelectedRef = $Script:DefaultRef; Die "simulated iex failure"'
        )
        Assert-True ($faultSource -ne $dryRunSource) "could not prepare in-memory iex error fixture"
        $iexFailed = $false
        try {
            $faultSource | Invoke-Expression | Out-Null
        } catch {
            $iexFailed = $true
            Assert-Contains $_.Exception.Message "install.ps1: simulated iex failure" "iex error"
        }
        Assert-True $iexFailed "iex error path did not throw"
        Assert-True $true "iex error returned to the caller"
    } finally {
        if ($null -eq $savedBaseUrl) { Remove-Item Env:KUJO_RELEASE_BASE_URL -ErrorAction SilentlyContinue } else { $env:KUJO_RELEASE_BASE_URL = $savedBaseUrl }
        if ($null -eq $savedRoot) { Remove-Item Env:KUJO_INSTALL_ROOT -ErrorAction SilentlyContinue } else { $env:KUJO_INSTALL_ROOT = $savedRoot }
        if ($null -eq $savedNoModify) { Remove-Item Env:KUJO_NO_MODIFY_PATH -ErrorAction SilentlyContinue } else { $env:KUJO_NO_MODIFY_PATH = $savedNoModify }
    }

    Write-Output "install.ps1 release-manifest contract passed (PowerShell $($PSVersionTable.PSVersion) / $($PSVersionTable.PSEdition))"
} finally {
    if (Test-Path -LiteralPath $tempRoot) {
        Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
    }
}
