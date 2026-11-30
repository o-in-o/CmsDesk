param(
    [switch]$Check,
    [string]$OutputDirectory = 'out/CmsDesk-Native'
)

$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$cargo = Get-Command cargo.exe -ErrorAction SilentlyContinue
if (!$cargo) {
    $cargoPath = Join-Path $env:USERPROFILE '.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/cargo.exe'
    $cargo = Get-Command $cargoPath -ErrorAction SilentlyContinue
}
if (!$cargo) { throw 'Установите стабильный Rust x86_64-pc-windows-msvc.' }

$locator = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio/Installer/vswhere.exe'
$visualStudio = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$visualStudio) { throw 'Требуются инструменты сборки MSVC x64.' }
$versionFile = Join-Path $visualStudio 'VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt'
$vc = Join-Path $visualStudio "VC/Tools/MSVC/$((Get-Content -Raw -LiteralPath $versionFile).Trim())"
$kits = (Get-ItemProperty -LiteralPath 'HKLM:/SOFTWARE/WOW6432Node/Microsoft/Windows Kits/Installed Roots').KitsRoot10
$sdk = Get-ChildItem -LiteralPath (Join-Path $kits 'Lib') -Directory |
    Where-Object {
        (Test-Path (Join-Path $_.FullName 'um/x64/user32.lib')) -and
        (Test-Path (Join-Path $_.FullName 'ucrt/x64/libucrt.lib')) -and
        (Test-Path (Join-Path $kits "bin/$($_.Name)/x64/rc.exe"))
    } |
    Sort-Object { [version]$_.Name } -Descending |
    Select-Object -First 1
if (!$sdk) { throw 'Требуется Windows SDK с библиотеками x64 и rc.exe.' }
$sdkTools = Join-Path $kits "bin/$($sdk.Name)/x64"

$previousPath = $env:Path
$previousLib = $env:LIB
Push-Location -LiteralPath $project
try {
    $env:Path = "$(Split-Path -Parent $cargo.Source);$vc/bin/Hostx64/x64;$sdkTools;$previousPath"
    $env:LIB = "$vc/lib/x64;$($sdk.FullName)/um/x64;$($sdk.FullName)/ucrt/x64"
    function Invoke-Cargo([string[]]$Arguments) {
        & $cargo.Source @Arguments
        if ($LASTEXITCODE -ne 0) { throw "Cargo завершился с кодом $LASTEXITCODE." }
    }
    if ($Check) {
        Invoke-Cargo @('fmt', '--all', '--check')
        Invoke-Cargo @('clippy', '--release', '--offline', '--locked', '--all-targets', '--', '-D', 'warnings')
        Invoke-Cargo @('test', '--release', '--offline', '--locked')
    }
    Invoke-Cargo @('build', '--release', '--offline', '--locked')
    $output = [IO.Path]::GetFullPath([IO.Path]::Combine($project, $OutputDirectory))
    New-Item -ItemType Directory -Force -Path $output | Out-Null
    Copy-Item -LiteralPath 'target/x86_64-pc-windows-msvc/release/CmsDesk.exe' -Destination $output
    Get-Item -LiteralPath (Join-Path $output 'CmsDesk.exe') | Select-Object FullName, Length
}
finally {
    Pop-Location
    $env:Path = $previousPath
    $env:LIB = $previousLib
}
