$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$targetRoot = Join-Path (Get-Location).Path 'target'
New-Item -ItemType Directory -Force -Path $targetRoot | Out-Null
$stage = Join-Path (Resolve-Path $targetRoot).Path ('bundle-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $stage | Out-Null
foreach ($item in 'compose.yml','deploy','branding','site','licenses','LICENSE','admin','README.md','SOURCES.md') {
    if ($item -eq 'admin') {
        New-Item -ItemType Directory -Path "$stage/admin" | Out-Null
        foreach ($part in 'Cargo.toml','Cargo.lock','Dockerfile','src','public') {
            Copy-Item -LiteralPath "admin/$part" -Destination "$stage/admin" -Recurse
        }
    } else { Copy-Item -LiteralPath $item -Destination $stage -Recurse }
}
foreach ($repo in 'client','client/packages/stoat.js','client/packages/solid-livekit-components') {
    $destination = Join-Path $stage $repo
    New-Item -ItemType Directory -Path $destination -Force | Out-Null
    $tar = "$stage/source.tar"
    git -C $repo archive HEAD -o $tar
    if ($LASTEXITCODE) { throw "Could not archive $repo" }
    tar -xf $tar -C $destination
    if ($LASTEXITCODE) { throw "Could not extract $repo" }
    Remove-Item -LiteralPath $tar
}
$archive = "$stage.zip"
Compress-Archive -Path "$stage/*" -DestinationPath $archive
$env:SKYNET_BUNDLE = $archive
cargo build --release --locked --features bundled
if ($LASTEXITCODE) { throw 'Windows build failed' }
$output = Join-Path $targetRoot 'release-assets'
New-Item -ItemType Directory -Force -Path $output | Out-Null
Copy-Item -LiteralPath target/release/skynet.exe -Destination "$output/Skynet-Windows-x64.exe"
$hash = (Get-FileHash "$output/Skynet-Windows-x64.exe" -Algorithm SHA256).Hash.ToLower()
"$hash  Skynet-Windows-x64.exe" | Set-Content "$output/SHA256SUMS.txt"
Write-Output $output
