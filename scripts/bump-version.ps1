# scripts/bump-version.ps1
# Mengulang nomor versi di Cargo.toml dari versi saat ini (MAJOR.MINOR.PATCH -> +1 di PATCH).
# Contoh penggunaan: powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1

param(
    [string]$Path = "Cargo.toml"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $Path)) {
    throw "File tidak ditemukan: $Path"
}

$text = Get-Content -Raw -LiteralPath $Path
$match = [regex]::Match($text, '(?m)^version = "([0-9]+\.[0-9]+\.[0-9]+)"')
if (-not $match.Success) {
    throw "Tidak ditemukan baris versi (version = ...) di $Path"
}

$current = $match.Groups[1].Value
$parts = $current.Split(".")
$patch = [int]$parts[2] + 1
$next = "$($parts[0]).$($parts[1]).$patch"

$newText = $text -replace [regex]::Escape($match.Value), ("version = `"$next`"")
Set-Content -LiteralPath $Path -Value $newText -NoNewline

Write-Host "Versi diubah: $current -> $next"
Write-Host "File: $Path"
