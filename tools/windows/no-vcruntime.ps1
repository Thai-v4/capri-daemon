# Vérifie que capri.exe et capri-hook.exe (et, si on les nomme, d'autres programmes : la CI y
# ajoute capri-setup.exe) ne dépendent pas du runtime C de Visual C++ (VCRUNTIME140.dll,
# MSVCP140.dll…), absent d'un Windows neuf : il y est lié par `.cargo/config.toml`
# (`+crt-static`). Lancé par la CI et la publication, sur leur runner Windows, après
# `cargo build --release`.
#
#   pwsh -NoProfile -File tools/windows/no-vcruntime.ps1 <dossier des programmes> [noms séparés par des virgules]
#
# Il affiche aussi la taille de chacun, en octets. Sans liste : capri.exe et capri-hook.exe. (Avec -File, chaque argument arrive en texte : la
# liste est un seul texte, coupé aux virgules.)
#
# L'outil : DUMPBIN /DEPENDENTS (« Dumps the names of the DLLs from which the image imports
# functions », documentation de Microsoft), qui vient des outils MSVC de Visual Studio. Ses
# chemins : vswhere, à sa place documentée (« Tools for detecting and managing Visual Studio
# instances »), puis la version des outils lue dans Microsoft.VCToolsVersion.default.txt (le
# wiki de vswhere, « Find VC »). Les runners Windows de GitHub ont Visual Studio 2022 avec
# Microsoft.VisualStudio.Component.VC.Tools.x86.x64, et VSWhere (leur README).
# Rien n'est téléchargé ; seuls les noms des DLL importées sont affichés.

param(
    [Parameter(Mandatory = $true)][string]$Folder,
    [string]$Programs = 'capri.exe,capri-hook.exe'
)

$ErrorActionPreference = 'Stop'

$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path $vswhere)) { throw "vswhere introuvable : $vswhere" }
$component = 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'
$vs = & $vswhere -latest -products * -requires $component -property installationPath
if (-not $vs) { throw 'aucun Visual Studio avec les outils MSVC x64' }
$version = Join-Path $vs 'VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt'
$tools = (Get-Content $version).Trim()
$dumpbin = Join-Path $vs "VC\Tools\MSVC\$tools\bin\Hostx64\x64\dumpbin.exe"
if (-not (Test-Path $dumpbin)) { throw "dumpbin introuvable : $dumpbin" }

$failed = $false
$names = @($Programs -split ',' | ForEach-Object { $_.Trim() } | Where-Object { $_ })
if ($names.Count -eq 0) { throw 'aucun programme à vérifier' }
foreach ($program in $names) {
    $path = Join-Path $Folder $program
    if (-not (Test-Path $path)) { throw "$path absent" }
    # sa taille, pour savoir ce que pèse chaque programme (ce que le Mac ne dit pas)
    "${program} : $((Get-Item $path).Length) octets"
    $dependents = & $dumpbin /NOLOGO /DEPENDENTS $path
    if ($LASTEXITCODE -ne 0) { throw "dumpbin a échoué sur $program" }
    # les lignes qui nomment une DLL, sans le reste de la sortie
    $dlls = @($dependents | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '\.dll$' })
    if ($dlls.Count -eq 0) { throw "dumpbin ne donne aucune DLL pour $program : sortie inattendue" }
    "${program} importe : $($dlls -join ', ')"
    $runtime = @($dlls | Where-Object { $_ -match '^(vcruntime|msvcp)' })
    if ($runtime.Count -gt 0) {
        "::error::$program dépend du runtime C de Visual C++ : $($runtime -join ', ')"
        $failed = $true
    }
}
if ($failed) { exit 1 }
"aucun ne dépend du runtime C de Visual C++ : $($names -join ', ')"
