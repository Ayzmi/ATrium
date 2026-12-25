# scripts/release.ps1
# Buat versi baru di Cargo.toml, commit, buat tag vX.Y.Z, lalu push ke GitHub
# beserta tag-nya. Tag yang di-push memicu .github/workflows/release.yml agar
# GitHub secara otomatis membuat rilis (release).
#
# Contoh penggunaan:
#   powershell -ExecutionPolicy Bypass -File scripts/release.ps1

param(
    [string]$Path = "Cargo.toml",
    [string]$Remote = "origin",
    [switch]$SkipBump
)

$ErrorActionPreference = "Stop"

# 1. Bumping versi
if (-not $SkipBump) {
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path (Split-Path -Parent $PSCommandPath) "bump-version.ps1") $Path
}

$text = Get-Content -Raw -LiteralPath $Path
$match = [regex]::Match($text, '(?m)^version = "([0-9]+\.[0-9]+\.[0-9]+)"')
if (-not $match.Success) { throw "Versi tidak ditemukan di $Path" }
$version = $match.Groups[1].Value
$tag = "v$version"

# 2. Commit perubahan versi
git add -A
$status = git status --porcelain
if ($status) {
    git commit -m "chore: bump version to $version"
} else {
    Write-Host "Tidak ada perubahan yang perlu di-commit (versi sudah di bump sebelumnya)."
}

# 3. Buat tag baru jika belum ada
$existingTags = git tag -l $tag
if (-not $existingTags) {
    git tag $tag
    Write-Host "Tag dibuat: $tag"
} else {
    Write-Host "Tag $tag sudah ada, dilewati."
}

# 4. Push branch dan tag ke GitHub
git push $Remote HEAD
git push $Remote $tag

Write-Host "Push selesai untuk branch dan tag $tag."

# 5. Buat GitHub release otomatis lewat API GitHub (jika token tersedia)
$token = $env:GITHUB_TOKEN
if ($token) {
    $body = @{
        tag_name    = $tag
        name        = "ATrium Browser $tag"
        body        = "Rilis $tag dari ATrium Browser."
        draft       = $false
        prerelease  = $false
    } | ConvertTo-Json -Compress

    $response = Invoke-RestMethod -Uri "https://api.github.com/repos/Ayzmi/ATrium/releases" `
        -Method Post `
        -Headers @{ Authorization = "Bearer $token"; Accept = "application/vnd.github+json" } `
        -Body $body
    Write-Host "GitHub release dibuat: $($response.html_url)"
} else {
    Write-Host "GITHUB_TOKEN tidak ditemukan di lingkungan; rilis GitHub akan dibuat otomatis oleh workflow saat tag ter-push."
}
