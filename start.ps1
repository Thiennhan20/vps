$ErrorActionPreference = "Stop"
$w64bin = "$env:LOCALAPPDATA\w64devkit\bin"
if (Test-Path $w64bin) {
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$w64bin;$env:PATH"
  if (-not $env:RUSTFLAGS) { $env:RUSTFLAGS = "-C link-self-contained=yes" }
} else {
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}
$env:BACKEND_PORT = if ($env:BACKEND_PORT) { $env:BACKEND_PORT } else { "3031" }
$env:FRONTEND_PORT = if ($env:FRONTEND_PORT) { $env:FRONTEND_PORT } else { "3030" }
$env:BACKEND_URL = if ($env:BACKEND_URL) { $env:BACKEND_URL } else { "http://127.0.0.1:$($env:BACKEND_PORT)" }

Write-Host "[nocturne] Building workspace..."
cargo build --workspace

Write-Host "[nocturne] Launching Backend API on port $($env:BACKEND_PORT)..."
$backend = Start-Process -FilePath "target\debug\cinema_backend.exe" -PassThru -NoNewWindow

try {
  for ($i = 0; $i -lt 30; $i++) {
    try {
      $r = Invoke-WebRequest -Uri "http://127.0.0.1:$($env:BACKEND_PORT)/api/health" -UseBasicParsing -TimeoutSec 2
      if ($r.StatusCode -eq 200) { break }
    } catch {
      Start-Sleep -Milliseconds 300
    }
  }
  Write-Host "[nocturne] Launching Frontend SSR on port $($env:FRONTEND_PORT)..."
  & "target\debug\cinema_frontend.exe"
} finally {
  if ($backend -and -not $backend.HasExited) {
    Stop-Process -Id $backend.Id -Force -ErrorAction SilentlyContinue
  }
}

