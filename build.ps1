# Builds WaveForm: WaveForm.exe (also copied to the project root, beside the engine), the
# self-contained app folder (the engine, its own Python and ffmpeg), WaveForm-Setup.exe and the
# signed update manifest. Run from PowerShell 7.
#
#   .\build.ps1                       next build number (x.y.z.W+1)
#   .\build.ps1 -Version 0.2.0.0      that version
#   .\build.ps1 -NoIncrement          the version in ui\VERSION as it is
#   .\build.ps1 -ExeOnly              WaveForm.exe only (no runtime, no installer)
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

# The engine's runtime, pinned: the bytes are checked against these hashes on every build.
$PythonVersion = "3.14.10"
$PythonZip = "python-$PythonVersion-embed-amd64.zip"
$PythonSha256 = "90905e64a840557d8c1bc4f5b74db3d7ee85e3ffb217611cac1c7813acea4159"
$Packages = @("numpy==2.5.5", "pillow==13.0.0", "moderngl==5.13.0", "glcontext==3.2.0")
# gyan.dev's essentials build, the build the engine was verified with (stviz\encode.py), from its GitHub mirror.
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

# ---------------------------------------------------------------------------------- the exe
# Cargo reads ui\.cargo\config.toml (static C runtime) and ui\rust-toolchain.toml from the current folder.
Push-Location $ui
try { Run cargo build --release --locked } finally { Pop-Location }
$builtExe = Join-Path $ui "target\release\WaveForm.exe"

$exeText = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($builtExe))
if ($exeText -match '(?i)vcruntime\d+\.dll|api-ms-win-crt-') {
    throw "WaveForm.exe links the C runtime dynamically; ui\.cargo\config.toml was not applied."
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
    Write-Host "Built WaveForm.exe ($newVersion)" -ForegroundColor Green
    return
}

# ---------------------------------------------------------------------------------- the app folder
$cache = Join-Path $ui "target\runtime-cache"
$stage = Join-Path $ui "target\publish\WaveForm"
New-Item -ItemType Directory -Force $cache | Out-Null
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item $builtExe $stage
foreach ($file in "config.toml", "palettes.json", "requirements.txt", "README.md", "LICENSE", "THIRD-PARTY-NOTICES.md") {
    Copy-Item (Join-Path $root $file) $stage
}
$stagedConfig = Join-Path $stage "config.toml"
[IO.File]::WriteAllText($stagedConfig, (Get-InstalledConfig ([IO.File]::ReadAllText($stagedConfig))), [Text.UTF8Encoding]::new($false))
foreach ($dir in "stviz", "shaders", "assets") {
    Copy-Item (Join-Path $root $dir) $stage -Recurse
}
Get-ChildItem $stage -Recurse -Directory -Filter "__pycache__" | Remove-Item -Recurse -Force

# Python: the embeddable distribution, its path file pointing at the packages and the engine.
$python = Join-Path $stage "runtime\python"
Expand-Archive (Get-Pinned "https://www.python.org/ftp/python/$PythonVersion/$PythonZip" $PythonZip $PythonSha256 $cache) $python
$pth = Get-ChildItem $python -Filter "python*._pth" | Select-Object -First 1
$zipName = (Get-ChildItem $python -Filter "python3*.zip" | Select-Object -First 1).Name
[IO.File]::WriteAllText($pth.FullName, "$zipName`r`n.`r`nLib\site-packages`r`n..\..`r`n")

# The packages, from wheels for exactly this Python (the build's own Python only runs pip).
$hostPython = Join-Path $root ".venv\Scripts\python.exe"
if (!(Test-Path $hostPython)) { $hostPython = "python" }
$wheels = Join-Path $cache "wheels"
$short = ($PythonVersion -split '\.')[0..1] -join '.'
Run $hostPython -m pip download --disable-pip-version-check --only-binary=:all: --no-deps --python-version $short --platform win_amd64 -d $wheels @Packages
Run $hostPython -m pip install --disable-pip-version-check --no-index --find-links $wheels --only-binary=:all: --no-deps --python-version $short --platform win_amd64 --no-compile --target (Join-Path $python "Lib\site-packages") @Packages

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

# The bundled engine must start: import everything and find ffmpeg, as the app runs it.
$env:PATH = "$ffmpeg;$env:PATH"
Push-Location $stage
try {
    $probe = & (Join-Path $python "python.exe") -X utf8 -c "import numpy, PIL, moderngl, glcontext, stviz.api, shutil, sys; assert shutil.which('ffmpeg') and shutil.which('ffprobe'); print(sys.version.split()[0], numpy.__version__)"
    if ($LASTEXITCODE -ne 0) { throw "The bundled engine does not start." }
    Write-Host "Bundled engine: Python $probe" -ForegroundColor Cyan
    # What a new user starts with: nothing of this channel's own, and settings the engine accepts.
    & (Join-Path $python "python.exe") -X utf8 -c "from stviz import api, config; c = config.load(user=False); own = [c['songs_dir'], c['title']['artist'], c.get('drops'), c['look'].get('pin')]; bad = api.checks(); assert not any(own) and not bad, (own, bad)"
    if ($LASTEXITCODE -ne 0) { throw "The installed copy's config.toml is not a new user's: see above." }
}
finally { Pop-Location }
Get-ChildItem $stage -Recurse -Directory -Filter "__pycache__" | Remove-Item -Recurse -Force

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
