# Install into the current user's profile without elevation.
& {
    $ErrorActionPreference = 'Stop'
    $arch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    if ($arch -ne 'AMD64') { throw 'Ideate for Windows requires an x64 installation.' }
    $dest = if ($env:IDEATE_BIN) { $env:IDEATE_BIN } else { Join-Path $env:LOCALAPPDATA 'Ideate\bin' }
    $base = 'https://github.com/pueo-labs/ideate/releases/download/v0.1.1'
    $stage = Join-Path $dest ('.stage-' + [guid]::NewGuid().ToString('N'))
    $null = New-Item -ItemType Directory -Path $stage -Force
    try {
        foreach ($name in 'ideate','ideate-desktop') {
            $asset = "$name-windows-x86_64.exe"
            $file = Join-Path $stage "$name.exe"
            $check = Join-Path $stage "$name.sha256"
            if ($env:IDEATE_RELEASE_DIR) {
                Copy-Item -LiteralPath (Join-Path $env:IDEATE_RELEASE_DIR $asset) -Destination $file
                Copy-Item -LiteralPath (Join-Path $env:IDEATE_RELEASE_DIR "$asset.sha256") -Destination $check
            } else {
                Invoke-WebRequest -UseBasicParsing -Uri "$base/$asset" -OutFile $file
                Invoke-WebRequest -UseBasicParsing -Uri "$base/$asset.sha256" -OutFile $check
            }
            $expected = ((Get-Content -LiteralPath $check -Raw).Trim() -split '\s+')[0]
            if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $expected) { throw "Checksum mismatch for $asset" }
            if (Test-Path -LiteralPath (Join-Path $dest "$name.exe") -PathType Container) { throw 'Invalid install destination' }
        }
        foreach ($name in 'ideate','ideate-desktop') {
            Move-Item -LiteralPath (Join-Path $stage "$name.exe") -Destination (Join-Path $dest "$name.exe") -Force
        }
    } finally {
        foreach ($file in 'ideate.exe','ideate-desktop.exe','ideate.sha256','ideate-desktop.sha256') {
            Remove-Item -LiteralPath (Join-Path $stage $file) -Force -ErrorAction SilentlyContinue
        }
        Remove-Item -LiteralPath $stage -ErrorAction SilentlyContinue
    }
    if (($env:Path -split ';') -notcontains $dest) { $env:Path = "$dest;$env:Path" }
    if (-not $env:IDEATE_BIN) {
        $old = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($old -split ';') -notcontains $dest) {
            [Environment]::SetEnvironmentVariable('Path', "$old;$dest", 'User')
        }
    }
    Write-Output "Installed to $dest. Run ideate review or ideate-desktop."
}
