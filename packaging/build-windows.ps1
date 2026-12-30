# Package Chilen as a portable zip and an MSI installer for Windows.
#
# Requires `wix` (WiX v5) on PATH.
# usage: packaging/build-windows.ps1 <binary> <version> <arch> <outdir>
param(
    [Parameter(Mandatory = $true, Position = 0)][string]$Binary,
    [Parameter(Mandatory = $true, Position = 1)][string]$Version,
    [Parameter(Mandatory = $true, Position = 2)][string]$Arch,
    [Parameter(Mandatory = $true, Position = 3)][string]$OutDir
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$name = "chilen-$Version-windows-$Arch"

# An MSI ProductVersion must be numeric x.y.z[.w]; the pre-release label lives
# in the file name and the window title instead.
$msiVersion = ($Version -split '-')[0]

$wixArch = switch ($Arch) {
    'x86_64' { 'x64' }
    'aarch64' { 'arm64' }
    default { throw "Unsupported architecture: $Arch" }
}

$work = Join-Path ([System.IO.Path]::GetTempPath()) ("chilen-pack-" + [System.IO.Path]::GetRandomFileName())
$stage = Join-Path $work $name
New-Item -ItemType Directory -Path $stage -Force | Out-Null
try {
    Copy-Item -LiteralPath $Binary -Destination (Join-Path $stage 'chilen.exe')
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination $stage
    Copy-Item -LiteralPath (Join-Path $root 'README.md') -Destination $stage
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

    Compress-Archive -Path $stage -DestinationPath (Join-Path $OutDir "$name.zip")

    wix build (Join-Path $PSScriptRoot 'windows/chilen.wxs') `
        -arch $wixArch `
        -d "Version=$msiVersion" `
        -d "Binary=$(Join-Path $stage 'chilen.exe')" `
        -d "License=$(Join-Path $stage 'LICENSE')" `
        -d "Readme=$(Join-Path $stage 'README.md')" `
        -o (Join-Path $OutDir "$name.msi")
    if ($LASTEXITCODE -ne 0) { throw "wix build failed with exit code $LASTEXITCODE" }
} finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
