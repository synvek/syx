# S3-I54: generate crates/syx-driver/assets/prelude_snapshot.bin (+ prelude_vm_image.rkyv
# + prelude_stdlib_mir.bin) from a release syx run. Windows counterpart of
# scripts/gen_prelude_snapshot.sh
#
# Chicken-egg: a tag-matching embed short-circuits ensure_prelude and writes no
# prelude_*.bin. This script zeros the assets and rebuilds tip syx first so cold
# store always runs, then rebuilds again so include_bytes picks up the new blobs.
#
# Safety: previous assets are backed up before truncate; any failure restores them
# so a failed gen cannot leave a 0-byte committed blob for check_prelude_embed.
$ErrorActionPreference = "Stop"

function Get-RepoRoot {
    $here = $PSScriptRoot
    if (-not $here) {
        $here = Split-Path -Parent $MyInvocation.MyCommand.Path
    }
    return (Resolve-Path (Join-Path $here "..")).Path
}

function Find-PreludeFiles([string]$CacheDir, [string]$Pattern) {
    if (-not (Test-Path -LiteralPath $CacheDir)) {
        return @()
    }
    # Do NOT use -Filter with -Recurse on Windows PowerShell 5.1 (misses matches).
    return @(Get-ChildItem -LiteralPath $CacheDir -Recurse -File -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -like $Pattern })
}

function Invoke-CargoRelease {
    $ErrorActionPreference = "Continue"
    & cargo build -p syx-cli --release
    $code = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($code -ne 0) { exit $code }
}

$Root = Get-RepoRoot
Set-Location -LiteralPath $Root

$HelloSrc = Join-Path $Root "examples\hello.sy"
if (-not (Test-Path -LiteralPath $HelloSrc)) {
    Write-Error "missing $HelloSrc"
    exit 1
}

$OutDir = Join-Path $Root "crates\syx-driver\assets"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutBin = Join-Path $OutDir "prelude_snapshot.bin"
$OutRkyv = Join-Path $OutDir "prelude_vm_image.rkyv"
$OutMir = Join-Path $OutDir "prelude_stdlib_mir.bin"

# Backup before truncate so a failed cold-store cannot leave 0-byte assets.
$BackupDir = Join-Path ([System.IO.Path]::GetTempPath()) ("syx-prelude-bak." + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $BackupDir | Out-Null
$BakBin = Join-Path $BackupDir "prelude_snapshot.bin"
$BakRkyv = Join-Path $BackupDir "prelude_vm_image.rkyv"
$BakMir = Join-Path $BackupDir "prelude_stdlib_mir.bin"
$HadBin = $false
$HadRkyv = $false
$HadMir = $false
if ((Test-Path -LiteralPath $OutBin) -and ((Get-Item -LiteralPath $OutBin).Length -gt 0)) {
    Copy-Item -LiteralPath $OutBin -Destination $BakBin -Force
    $HadBin = $true
}
if ((Test-Path -LiteralPath $OutRkyv) -and ((Get-Item -LiteralPath $OutRkyv).Length -gt 0)) {
    Copy-Item -LiteralPath $OutRkyv -Destination $BakRkyv -Force
    $HadRkyv = $true
}
if ((Test-Path -LiteralPath $OutMir) -and ((Get-Item -LiteralPath $OutMir).Length -gt 0)) {
    Copy-Item -LiteralPath $OutMir -Destination $BakMir -Force
    $HadMir = $true
}

function Restore-PreludeAssets {
    if ($HadBin -and (Test-Path -LiteralPath $BakBin)) {
        Copy-Item -LiteralPath $BakBin -Destination $OutBin -Force
        Write-Warning "restored $OutBin from pre-gen backup"
    }
    if ($HadRkyv -and (Test-Path -LiteralPath $BakRkyv)) {
        Copy-Item -LiteralPath $BakRkyv -Destination $OutRkyv -Force
        Write-Warning "restored $OutRkyv from pre-gen backup"
    }
    if ($HadMir -and (Test-Path -LiteralPath $BakMir)) {
        Copy-Item -LiteralPath $BakMir -Destination $OutMir -Force
        Write-Warning "restored $OutMir from pre-gen backup"
    }
}

$Work = $null
try {
    Write-Host "invalidating embed assets so cold store can run…"
    [System.IO.File]::WriteAllBytes($OutBin, [byte[]]@())
    [System.IO.File]::WriteAllBytes($OutRkyv, [byte[]]@())
    [System.IO.File]::WriteAllBytes($OutMir, [byte[]]@())

    Write-Host "building tip syx (empty embed)…"
    Invoke-CargoRelease

    $SyxBin = Join-Path $Root "target\release\syx.exe"
    if (-not (Test-Path -LiteralPath $SyxBin)) {
        throw "missing $SyxBin after build"
    }

    $Work = Join-Path ([System.IO.Path]::GetTempPath()) ("syx-gen-prelude." + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Force -Path $Work | Out-Null
    Copy-Item -LiteralPath $HelloSrc -Destination (Join-Path $Work "hello.sy")
    $Hello = Join-Path $Work "hello.sy"

    # C-5h: permission sandbox default-on; prelude/stdlib includes env HostFns → S024
    # without opt-out. Trusted embed generation opts out (≠ claiming OS sandbox).
    Write-Host "cold-compiling prelude via $SyxBin run --no-permission-sandbox --with-cache…"
    $ErrorActionPreference = "Continue"
    & $SyxBin run --no-permission-sandbox --with-cache $Hello | Out-Null
    $runExit = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($runExit -ne 0) {
        throw "syx run --no-permission-sandbox --with-cache failed (exit $runExit)"
    }

    $CacheDir = Join-Path $Work "target\cache"
    $PreludeHits = Find-PreludeFiles $CacheDir 'prelude_*.bin'
    if ($PreludeHits.Count -eq 0 -or $PreludeHits[0].Length -eq 0) {
        Write-Host "cache tree under $CacheDir :"
        if (Test-Path -LiteralPath $Work) {
            Get-ChildItem -LiteralPath $Work -Recurse -File -ErrorAction SilentlyContinue |
                Select-Object -First 50 |
                ForEach-Object { Write-Host $_.FullName }
        }
        throw "no prelude_*.bin produced under $CacheDir"
    }
    $Prelude = $PreludeHits[0]
    Copy-Item -LiteralPath $Prelude.FullName -Destination $OutBin -Force
    Write-Host "wrote $OutBin ($($Prelude.Length) bytes) from $($Prelude.FullName)"

    $RkyvHits = Find-PreludeFiles $CacheDir 'prelude_*.rkyv'
    if ($RkyvHits.Count -eq 0 -or $RkyvHits[0].Length -eq 0) {
        Write-Host "cache tree under $CacheDir :"
        if (Test-Path -LiteralPath $Work) {
            Get-ChildItem -LiteralPath $Work -Recurse -File -ErrorAction SilentlyContinue |
                Select-Object -First 50 |
                ForEach-Object { Write-Host $_.FullName }
        }
        throw "no prelude_*.rkyv produced under $CacheDir (empty rkyv → ~2MB bincode stall on Windows)"
    }
    Copy-Item -LiteralPath $RkyvHits[0].FullName -Destination $OutRkyv -Force
    Write-Host "wrote $OutRkyv ($($RkyvHits[0].Length) bytes) from $($RkyvHits[0].FullName)"

    Write-Host "cold-compiling stdlib MIR via $SyxBin run --no-permission-sandbox --wasm --with-cache…"
    $ErrorActionPreference = "Continue"
    & $SyxBin run --no-permission-sandbox --wasm --with-cache $Hello | Out-Null
    $wasmExit = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($wasmExit -ne 0) {
        throw "syx run --no-permission-sandbox --wasm --with-cache failed (exit $wasmExit)"
    }

    $MirHits = Find-PreludeFiles $CacheDir 'stdlib_mir_*.bin'
    if ($MirHits.Count -eq 0 -or $MirHits[0].Length -eq 0) {
        Write-Host "cache tree under $CacheDir :"
        if (Test-Path -LiteralPath $Work) {
            Get-ChildItem -LiteralPath $Work -Recurse -File -ErrorAction SilentlyContinue |
                Select-Object -First 50 |
                ForEach-Object { Write-Host $_.FullName }
        }
        throw "no stdlib_mir_*.bin produced under $CacheDir"
    }
    Copy-Item -LiteralPath $MirHits[0].FullName -Destination $OutMir -Force
    Write-Host "wrote $OutMir ($($MirHits[0].Length) bytes) from $($MirHits[0].FullName)"

    # Release CI sets SYX_GEN_PRELUDE_SKIP_REBUILD=1: assets are enough for the
    # subsequent full-native build's include_bytes; skip a redundant tip rebuild.
    if ($env:SYX_GEN_PRELUDE_SKIP_REBUILD -eq "1") {
        Write-Host "skipping tip rebuild (SYX_GEN_PRELUDE_SKIP_REBUILD=1) — caller must full-native build + check_prelude_embed"
        Write-Host "done — assets ready at $OutBin / $OutRkyv / $OutMir"
        exit 0
    }

    Write-Host "rebuilding syx so include_bytes picks up the assets…"
    Invoke-CargoRelease

    Write-Host "verifying embed hit…"
    $check = Join-Path $PSScriptRoot "check_prelude_embed.ps1"
    $ErrorActionPreference = "Continue"
    & $check $SyxBin
    $checkExit = $LASTEXITCODE
    $ErrorActionPreference = "Stop"
    if ($checkExit -ne 0) {
        throw "check_prelude_embed.ps1 failed (exit $checkExit)"
    }

    Write-Host "done — assets ready at $OutBin / $OutRkyv / $OutMir (gitignored; do not commit)"
}
catch {
    # Restore before Write-Error: Stop preference would otherwise skip restore.
    Restore-PreludeAssets
    Write-Host "ERROR: $_" -ForegroundColor Red
    exit 1
}
finally {
    if ($Work -and (Test-Path -LiteralPath $Work)) {
        Remove-Item -LiteralPath $Work -Recurse -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $BackupDir) {
        Remove-Item -LiteralPath $BackupDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
