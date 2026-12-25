# ATrium

Browser ringan yang dibangun pakai Rust. Proyek iseng tapi serius — tujuan
akhirnya bikin browser yang cepat, simpel, dan enak dipakai sehari-hari.

Saat ini masih tahap awal (prototype). Baru bisa buka satu halaman, ada
address bar, dan belum ada tab. Fitur lain nyusul pelan-pelan.

## Yang sudah jalan

- Jendela browser pakai `tao`, halaman web di-render lewat `wry`
  (WebView2 di Windows, WebKit di macOS)
- Buka halaman awal `https://example.com` waktu pertama dijalankan
- Address bar:
  - `Ctrl+L` atau `Alt+D` buka address bar
  - ketik alamat lalu `Enter` buat pindah
  - `Backspace` hapus, `Escape` batal

## Jalanin

Butuh Rust (stable) dan WebView2 runtime (biasanya udah ada di Windows).

```powershell
cargo run
```

## Build & test

```powershell
cargo build
cargo test
```

## Rilis

Versi ada di `Cargo.toml`. Buat naikin versi:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1
```

Buat commit versi baru, bikin tag, dan push sekaligus:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/release.ps1
```

Atau manual:

```powershell
git tag v0.1.0
git push origin main --tags
```

Setiap tag `v*` yang di-push bakal otomatis bikin GitHub Release lewat
Actions (`.github/workflows/release.yml`).

## Struktur

```
src/main.rs   entry point, window + address bar
src/tabs.rs   tempat fitur tab nanti
scripts/      helper buat versi & rilis
```

## Catatan

Belum ada extension, bookmark, ato multi-tab. Semua masih sederhana biar
gampang dikembangin. Kalau mau bantu, silakan.
