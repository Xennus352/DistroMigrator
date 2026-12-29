param(
  [ValidateSet('auto', 'exe', 'msi')]
  [string]$Format = 'auto'
)

$ErrorActionPreference = 'Stop'
$Repo = 'Xennus352/DistroMigrator'
$ApiUrl = "https://api.github.com/repos/$Repo/releases/latest"

Write-Host "Fetching latest DistroMigrator release..." -ForegroundColor Cyan
$Release = Invoke-RestMethod -Uri $ApiUrl -Headers @{
  Accept = 'application/vnd.github+json'
  'User-Agent' = 'DistroMigrator-Installer'
}

$Tag = $Release.tag_name
$Assets = @($Release.assets)

$Chosen = $null
if ($Format -eq 'msi') {
  $Chosen = $Assets | Where-Object { $_.name -like '*.msi' } | Select-Object -First 1
} else {
  $Chosen = $Assets | Where-Object { $_.name -like '*-setup.exe' } | Select-Object -First 1
  if (-not $Chosen) {
    $Chosen = $Assets | Where-Object { $_.name -like '*.msi' } | Select-Object -First 1
  }
}

if (-not $Chosen) {
  throw "No Windows installer package found in release $Tag."
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("DistroMigrator-" + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $TempDir | Out-Null

try {
  $InstallerPath = Join-Path $TempDir $Chosen.name
  Write-Host "Downloading $($Chosen.name) ($Tag)..." -ForegroundColor Cyan
  Invoke-WebRequest -Uri $Chosen.browser_download_url -OutFile $InstallerPath

  $ChecksumsAsset = $Assets | Where-Object { $_.name -eq 'CHECKSUMS.txt' } | Select-Object -First 1
  if ($ChecksumsAsset) {
    Write-Host "Verifying SHA-256 checksum..." -ForegroundColor Cyan
    $ChecksumsText = (Invoke-WebRequest -Uri $ChecksumsAsset.browser_download_url).Content
    $EscapedName = [regex]::Escape($Chosen.name)
    $Match = [regex]::Match($ChecksumsText, "(?m)^([a-f0-9]{64})\s+\*?(?:.*/)?$EscapedName$")
    if ($Match.Success) {
      $Expected = $Match.Groups[1].Value.ToLowerInvariant()
      $Actual = (Get-FileHash -Path $InstallerPath -Algorithm SHA256).Hash.ToLowerInvariant()
      if ($Expected -ne $Actual) {
        throw "Checksum mismatch! Expected $Expected, got $Actual."
      }
      Write-Host "SHA-256 verified." -ForegroundColor Green
    }
  }

  Write-Host "Launching installer..." -ForegroundColor Cyan
  if ($Chosen.name -like '*.msi') {
    Start-Process -FilePath 'msiexec.exe' -ArgumentList @('/i', "`"$InstallerPath`"") -Wait
  } else {
    Start-Process -FilePath $InstallerPath -Wait
  }
  Write-Host "DistroMigrator $Tag installation finished." -ForegroundColor Green
} finally {
  Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}
