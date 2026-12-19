#Requires -Version 5.1
<#
.SYNOPSIS
Extract a verified Windows x64 build of LibreOffice for Sea Learning only.
An existing system LibreOffice or LUMINA_SOFFICE can also be used instead.
#>
[CmdletBinding()]
param([string]$MsiPath)
$ErrorActionPreference = 'Stop'
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$destination = Join-Path $project '.local\libreoffice'
$binary = Join-Path $destination 'program\soffice.com'
function Initialize-PreviewProfile {
    $template = Join-Path $project '.local\office-template'
    $ready = Join-Path $template 'ready'
    if (Test-Path -LiteralPath $ready -PathType Leaf) { return }
    $userProfilePath = Join-Path $template 'user'
    New-Item -ItemType Directory -Force -Path $userProfilePath | Out-Null
    Copy-Item -LiteralPath (Join-Path $project 'src\server\office-profile.xcu') -Destination (Join-Path $userProfilePath 'registrymodifications.xcu') -Force
    $blank = Join-Path $template 'initial.txt'
    Set-Content -LiteralPath $blank -Value 'Sea Learning' -Encoding Ascii
    $profile = ([uri]$template).AbsoluteUri
    & $binary "-env:UserInstallation=$profile" --headless --norestore --nodefault --nologo --convert-to pdf --outdir $template $blank
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath (Join-Path $template 'initial.pdf'))) {
        throw 'Inisialisasi pratinjau gagal.'
    }
    Set-Content -LiteralPath $ready -Value '26.8.3' -Encoding Ascii
}
if (Test-Path -LiteralPath $binary -PathType Leaf) {
    Initialize-PreviewProfile
    & $binary --headless --version
    exit $LASTEXITCODE
}

$version = '26.8.3'
$file = "LibreOffice_$($version)_Win_x86-64.msi"
$sha256 = '0e6918c273eabbdbbd800ee0dacbbf130a14c13c2e4cec861b06dd59e015bf94'
$tools = Join-Path $project 'target\tools'
New-Item -ItemType Directory -Path $tools -Force | Out-Null
if (-not $MsiPath) {
    $MsiPath = Join-Path $tools $file
    if (-not (Test-Path -LiteralPath $MsiPath) -or (Get-FileHash -LiteralPath $MsiPath -Algorithm SHA256).Hash -ne $sha256) {
        $url = "https://download.documentfoundation.org/libreoffice/stable/$version/win/x86_64/$file"
        & curl.exe --fail --location --proto '=https' --retry 3 --continue-at - --output $MsiPath $url
        if ($LASTEXITCODE -ne 0) { throw "Unduhan belum selesai. Ulangi perintah atau gunakan -MsiPath untuk $file." }
    }
}
$package = (Resolve-Path -LiteralPath $MsiPath).Path
if ((Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash -ne $sha256) {
    throw "SHA-256 tidak sesuai untuk $file. Periksa unduhan terlebih dahulu."
}
$signature = Get-AuthenticodeSignature -LiteralPath $package
if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch 'CN=The Document Foundation') {
    throw 'Tanda tangan LibreOffice tidak valid.'
}
if (Test-Path -LiteralPath $destination) { throw "Periksa folder yang sudah ada di $destination." }
New-Item -ItemType Directory -Path $destination | Out-Null
$log = Join-Path $tools 'office-extract.log'
$arguments = @('/a', ('"' + $package + '"'), '/qn', '/norestart', ('TARGETDIR="' + $destination + '"'), '/log', ('"' + $log + '"'))
$job = Start-Process -FilePath "$env:WINDIR\System32\msiexec.exe" -ArgumentList $arguments -Wait -PassThru -WindowStyle Hidden
if ($job.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $binary)) {
    throw "Ekstraksi gagal. Lihat $log."
}
Initialize-PreviewProfile
& $binary --headless --version
exit $LASTEXITCODE
