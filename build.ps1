# Builds WaveForm: the app (ui\, WaveForm.exe, also copied to the project root), its engine (engine\, waveform-engine.exe) and
# the program that times lyrics (speech\, waveform-speech.exe); then the self-contained app folder (with its own ffmpeg),
# WaveForm-Setup.exe and the signed update manifest. Run from PowerShell 7.
#
#   .\build.ps1                       next build number (x.y.z.W+1)
#   .\build.ps1 -Version 0.2.0.0      that version
#   .\build.ps1 -NoIncrement          the version in ui\VERSION as it is
#   .\build.ps1 -ExeOnly              the three programs only (no app folder, no installer)
#   .\build.ps1 -SignOnly             sign artifacts\WaveForm-Setup.exe's update manifest, nothing else (the
#                                     release workflow's own step: the key never meets the build)
param(
    [string]$Version,
    [switch]$NoIncrement,
    [switch]$ExeOnly,
    [switch]$SignOnly
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

# ffmpeg, pinned: the bytes are checked against this hash on every build. gyan.dev's essentials build, the one the engine was
# verified with, from its GitHub mirror.
$FfmpegVersion = "8.0.1"
$FfmpegZip = "ffmpeg-$FfmpegVersion-essentials_build.zip"
$FfmpegSha256 = "e2aaeaa0fdbc397d4794828086424d4aaa2102cef1fb6874f6ffd29c0b88b673"

$root = $PSScriptRoot
$ui = Join-Path $root "ui"
$versionPath = Join-Path $ui "VERSION"

function Run {
    & $args[0] @($args | Select-Object -Skip 1)
    if ($LASTEXITCODE -ne 0) { throw "$($args -join ' ') failed" }
}

function Get-Pinned([string]$Url, [string]$File, [string]$Sha256, [string]$Cache) {
    $path = Join-Path $Cache $File
    if (!(Test-Path $path)) {
        Write-Host "Downloading $File"
        Invoke-WebRequest $Url -OutFile "$path.download"
        Move-Item "$path.download" $path -Force
    }
    $actual = (Get-FileHash $path -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $Sha256) {
        Remove-Item $path -Force
        throw "$File has SHA-256 $actual, expected $Sha256."
    }
    $path
}

# config.toml as an installed copy gets it: this folder's, without what is this channel's own. Its drop lists and pinned
# looks are kept by a song's title alone, so they put its drops on anyone's song of the same name ("Cosmic", "Weightless");
# its artist name went on everyone's title card, and its songs folder was the first thing a new user was told is missing.
# Videos go to the user's Videos folder, not the app's own (Settings changes all of these; user.json holds the choices).
function Get-InstalledConfig([string]$Text) {
    $own = $false
    $kept = foreach ($line in $Text -split '\r?\n') {
        if ($line -match '^\s*\[') { $own = $line -match '^\s*\[(drops|look\.pin)\]' }
        if ($own -or $line -match '^(preview|review|stress)_song\s*=') { continue }    # (the last: the developers' tools' songs)
        $line
    }
    $config = $kept -join "`n"
    foreach ($set in @(@("songs_dir", ""), @("output_dir", "~/Videos/WaveForm"), @("artist", ""))) {
        $pattern = "(?m)^($($set[0])\s*=\s*)`"[^`"]*`""
        if ([regex]::Matches($config, $pattern).Count -ne 1) { throw "config.toml has no one $($set[0]) line to set for the installed copy." }
        $config = [regex]::Replace($config, $pattern, "`${1}`"$($set[1])`"")
    }
    $config
}

function Write-SignedUpdateManifest([string]$Version, [string]$SetupPath, [string]$ManifestPath, [string]$SignaturePath) {
    $setup = Get-Item $SetupPath
    # Releases are tagged v<version>; the app accepts no other tag or asset name.
    $manifest = [ordered]@{
        schemaVersion = 1
        version = $Version
        tag = "v$Version"
        assetName = "WaveForm-Setup.exe"
        downloadUrl = "https://github.com/rockenrooster/WaveForm/releases/download/v$Version/WaveForm-Setup.exe"
        sha256 = (Get-FileHash $SetupPath -Algorithm SHA256).Hash.ToLowerInvariant()
        sizeBytes = $setup.Length
        createdUtc = (Get-Date).ToUniversalTime().ToString("o")
    } | ConvertTo-Json -Compress
    [IO.File]::WriteAllText($ManifestPath, $manifest, [Text.UTF8Encoding]::new($false))

    $key = $env:WAVEFORM_UPDATE_SIGNING_PRIVATE_KEY_PEM
    $keyFile = Join-Path $root "keys\update-signing-private.pem"
    if ([string]::IsNullOrWhiteSpace($key) -and (Test-Path $keyFile)) {
        $key = Get-Content $keyFile -Raw
    }
    if ([string]::IsNullOrWhiteSpace($key)) {
        Remove-Item $ManifestPath, $SignaturePath -Force -ErrorAction SilentlyContinue
        if ($SignOnly) { throw "WAVEFORM_UPDATE_SIGNING_PRIVATE_KEY_PEM (or keys\update-signing-private.pem) is required to sign." }
        if ($env:GITHUB_ACTIONS -ne "true") { Write-Warning "No signing key (keys\update-signing-private.pem); skipped the signed update manifest." }
        return
    }
    $rsa = [Security.Cryptography.RSA]::Create()
    try {
        $rsa.ImportFromPem($key)
        $signature = $rsa.SignData([IO.File]::ReadAllBytes($ManifestPath), [Security.Cryptography.HashAlgorithmName]::SHA256, [Security.Cryptography.RSASignaturePadding]::Pkcs1)
        [IO.File]::WriteAllBytes($SignaturePath, $signature)
    }
    finally {
        $rsa.Dispose()
    }

    # The key the installed copies trust is the one compiled into the app: a manifest it would refuse is not published.
    $source = Get-Content (Join-Path $ui "src\update\mod.rs") -Raw
    $match = [regex]::Match($source, 'PUBLIC_KEY_PEM: &str = "(-----BEGIN PUBLIC KEY-----[^"]+-----END PUBLIC KEY-----)"')
    if (!$match.Success) { throw "PUBLIC_KEY_PEM not found in ui\src\update\mod.rs." }
    $public = [Security.Cryptography.RSA]::Create()
    try {
        $public.ImportFromPem($match.Groups[1].Value)
        $ok = $public.VerifyData([IO.File]::ReadAllBytes($ManifestPath), [IO.File]::ReadAllBytes($SignaturePath),
            [Security.Cryptography.HashAlgorithmName]::SHA256, [Security.Cryptography.RSASignaturePadding]::Pkcs1)
    }
    finally {
        $public.Dispose()
    }
    if (!$ok) {
        Remove-Item $ManifestPath, $SignaturePath -Force -ErrorAction SilentlyContinue
        throw "The signing key is not the one the app trusts (ui\src\update\mod.rs): installed copies would refuse this update."
    }
}

# ---------------------------------------------------------------------------------- version
$current = (Get-Content $versionPath -Raw).Trim()
if ($current -notmatch '^(\d+)\.(\d+)\.(\d+)\.(\d+)$') { throw "ui\VERSION must be x.y.z.w" }
if ($Version) {
    if ($Version -notmatch '^\d+\.\d+\.\d+\.\d+$') { throw "Version must be x.y.z.w" }
    $newVersion = $Version
}
elseif ($NoIncrement -or $ExeOnly -or $SignOnly) {
    $newVersion = $current
}
else {
    $newVersion = "$($matches[1]).$($matches[2]).$($matches[3]).$([int]$matches[4] + 1)"
}
[IO.File]::WriteAllText($versionPath, "$newVersion`n")

if ($SignOnly) {
    $setup = Join-Path $root "artifacts\WaveForm-Setup.exe"
    if (!(Test-Path $setup)) { throw "Build first: $setup is missing." }
    Write-SignedUpdateManifest -Version $newVersion -SetupPath $setup -ManifestPath "$setup.manifest.json" -SignaturePath "$setup.manifest.sig"
    Write-Host "Signed the update manifest for $newVersion" -ForegroundColor Green
    return
}

# ---------------------------------------------------------------------------------- the programs
# Cargo reads each project's .cargo\config.toml and rust-toolchain.toml from the current folder.
function Build([string]$Folder, [string]$Exe) {
    Push-Location (Join-Path $root $Folder)
    try { Run cargo build --release --locked | Out-Host } finally { Pop-Location }
    Join-Path $root "$Folder\target\release\$Exe"
}
$builtExe = Build "ui" "WaveForm.exe"
$builtEngine = Build "engine" "waveform-engine.exe"
$builtSpeech = Build "speech" "waveform-speech.exe"

foreach ($exe in $builtExe, $builtEngine) {
    $exeText = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($exe))
    if ($exeText -match '(?i)vcruntime\d+\.dll|api-ms-win-crt-') {
        throw "$exe links the C runtime dynamically; its .cargo\config.toml was not applied."
    }
}
$check = Start-Process $builtExe -ArgumentList "--self-check" -NoNewWindow -Wait -PassThru
if ($check.ExitCode -ne 0) { throw "WaveForm.exe --self-check failed with exit code $($check.ExitCode)" }

try {
    Copy-Item $builtExe (Join-Path $root "WaveForm.exe") -Force
}
catch {
    Write-Warning "Could not replace WaveForm.exe in the project folder (is it running?)."
}
if ($ExeOnly) {
    Write-Host "Built WaveForm.exe, its engine and its listener ($newVersion)" -ForegroundColor Green
    return
}

# ---------------------------------------------------------------------------------- the app folder
$cache = Join-Path $ui "target\runtime-cache"
$stage = Join-Path $ui "target\publish\WaveForm"
New-Item -ItemType Directory -Force $cache | Out-Null
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item $builtExe, $builtEngine, $builtSpeech $stage
foreach ($file in "config.toml", "palettes.json", "README.md", "LICENSE", "THIRD-PARTY-NOTICES.md") {
    Copy-Item (Join-Path $root $file) $stage
}
$stagedConfig = Join-Path $stage "config.toml"
[IO.File]::WriteAllText($stagedConfig, (Get-InstalledConfig ([IO.File]::ReadAllText($stagedConfig))), [Text.UTF8Encoding]::new($false))
foreach ($dir in "shaders", "assets", "licenses") {
    Copy-Item (Join-Path $root $dir) $stage -Recurse
}

# waveform-speech.exe and the library it loads (CTranslate2's) use Microsoft's C++ runtime. Most PCs have it, not every one: it
# goes beside the program, from the files Visual Studio lets a program bring along.
$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$crt = Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory | Sort-Object { $_.Parent.Parent.Name -as [version] } | Select-Object -Last 1
if (!$crt) { throw "Visual Studio's C++ runtime files were not found under $vs\VC\Redist." }
# Never one older than the library was built for (its linker, 14.44): it could crash, and this one is found before Windows' own.
$crtVersion = [version](Get-Item (Join-Path $crt "msvcp140.dll")).VersionInfo.FileVersion
if ($crtVersion -lt [version]"14.44") { throw "Visual Studio's C++ runtime is $crtVersion; the speech library needs 14.44 or later." }
foreach ($dll in "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll") { Copy-Item (Join-Path $crt $dll) $stage }

# ffmpeg and ffprobe, with their licence.
$ffmpeg = Join-Path $stage "runtime\ffmpeg"
$unpacked = Join-Path $cache "ffmpeg-$FfmpegVersion"
if (!(Test-Path (Join-Path $unpacked "bin\ffmpeg.exe"))) {
    $zip = Get-Pinned "https://github.com/GyanD/codexffmpeg/releases/download/$FfmpegVersion/$FfmpegZip" $FfmpegZip $FfmpegSha256 $cache
    Remove-Item $unpacked -Recurse -Force -ErrorAction SilentlyContinue
    Expand-Archive $zip $cache
    Rename-Item (Join-Path $cache "ffmpeg-$FfmpegVersion-essentials_build") $unpacked
}
New-Item -ItemType Directory -Force $ffmpeg | Out-Null
Copy-Item (Join-Path $unpacked "bin\ffmpeg.exe"), (Join-Path $unpacked "bin\ffprobe.exe") $ffmpeg
Copy-Item (Join-Path $unpacked "LICENSE") (Join-Path $ffmpeg "LICENSE.txt")
Copy-Item (Join-Path $unpacked "README.txt") (Join-Path $ffmpeg "README.txt")

# The staged programs must start and work where they are, with nothing of this computer's PATH but Windows and the bundled
# ffmpeg: the scenes and settings, a short made-up song decoded and analysed (nothing is written here), the listener's own
# words.
$path = $env:PATH
$song = Join-Path ([IO.Path]::GetTempPath()) "waveform-build-probe.wav"
$env:PATH = "$ffmpeg;$env:SystemRoot\System32"
Push-Location $stage
try {
    # (new-user: and nothing of this channel's own in the settings a new user starts with)
    Run (Join-Path $stage "waveform-engine.exe") dev checks new-user
    Run (Join-Path $stage "waveform-engine.exe") dev synth-song $song 30
    Run (Join-Path $stage "waveform-engine.exe") dev listen $song
    & (Join-Path $stage "waveform-speech.exe") 2>$null
    if ($LASTEXITCODE -ne 2) { throw "The staged waveform-speech.exe does not start." }
}
finally { Pop-Location; $env:PATH = $path; Remove-Item $song -ErrorAction SilentlyContinue }
# Only what was put there goes out: nothing a program wrote while it was tried (a cache names the songs of this computer).
$known = "WaveForm.exe", "waveform-engine.exe", "waveform-speech.exe", "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "config.toml", "palettes.json", "README.md",
    "LICENSE", "THIRD-PARTY-NOTICES.md", "licenses", "shaders", "assets", "runtime"
$other = @(Get-ChildItem $stage -Force | Where-Object { $_.Name -notin $known } | ForEach-Object Name)
if ($other) { throw "The app folder holds what does not belong in it: $($other -join ', ')." }

# ---------------------------------------------------------------------------------- installer
$artifacts = Join-Path $root "artifacts"
New-Item -ItemType Directory -Force $artifacts | Out-Null
$setup = Join-Path $artifacts "WaveForm-Setup.exe"
$manifest = "$setup.manifest.json"
$signature = "$setup.manifest.sig"
Remove-Item $setup, "$setup.sha256", $manifest, $signature -Force -ErrorAction SilentlyContinue

$iscc = (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
foreach ($candidate in (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"), (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")) {
    if (!$iscc -and (Test-Path $candidate)) { $iscc = $candidate }
}
if (!$iscc) { $iscc = "ISCC.exe" }
if (!(Test-Path $iscc)) {
    if ($env:GITHUB_ACTIONS -eq "true") { throw "Inno Setup 6 is required to build WaveForm-Setup.exe." }
    Write-Warning "Inno Setup 6 not found; skipped WaveForm-Setup.exe. The app folder is $stage"
    return
}
Run $iscc /Q "/DAppVersion=$newVersion" "/DSourceDir=$stage" "/DOutputDir=$artifacts" (Join-Path $root "installer\WaveForm.iss")
"$((Get-FileHash $setup -Algorithm SHA256).Hash.ToLowerInvariant())  WaveForm-Setup.exe" | Set-Content "$setup.sha256"
Write-SignedUpdateManifest -Version $newVersion -SetupPath $setup -ManifestPath $manifest -SignaturePath $signature

Write-Host "Built $setup ($newVersion, $([math]::Round((Get-Item $setup).Length / 1MB, 1)) MB)" -ForegroundColor Green
