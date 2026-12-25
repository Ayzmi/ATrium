# ATrium Browser

Browser ringan dan modern yang dibangun dari nol menggunakan bahasa Rust.
Proyek ini dibuat sendiri oleh Ayzmi, bukan fork atau adaptasi dari proyek
lain. Fokusnya adalah membuat pengalaman menjelajah web yang cepat dan
ringan, dengan arsitektur yang simpel sehingga mudah dipelihara.

## Fitur (versi 0.1.0 - prototype)

- Satu jendela browser dengan rendering halaman web menggunakan WebView2
  (Windows) dan WebKit (macOS) melalui `tao` dan `wry`
- Halaman default saat pertama kali dibuka: `https://example.com`
- Address bar ringan:
  - Tekan `Ctrl+L` atau `Alt+D` untuk membuka address bar
  - Ketik alamat lalu tekan `Enter` untuk navigasi
  - `Backspace` menghapus karakter sebelumnya, `Escape` membatalkan
- Struktur modul dasar untuk fitur tab di versi berikutnya (`src/tabs.rs`)

## Cara menjalankan

Persyaratan: Windows (WebView2 runtime perlu terpasang di perangkat target).

```powershell
cargo run
```

Setelah berhasil, jendela browser akan terbuka dan menampilkan halaman contoh.
Tekan `Ctrl+L` lalu ketik alamat web untuk menavigasi ke situs lain.

## Membangun

```powershell
cargo build
cargo check
cargo test
```

## Mendistribusikan / Rilis

Proyek ini memiliki skrip dan workflow otomatis untuk versi dan tag:

- `scripts/bump-version.ps1` - mengulang nomor versi di `Cargo.toml`
- `scripts/release.ps1` - commit versi baru, buat tag `vX.Y.Z`, dan push ke GitHub
- `.github/workflows/release.yml` - saat tag `v*` di-push, GitHub Actions akan
  membuat rilis (release) secara otomatis melalui GitHub API

Alur rilis umum:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/bump-version.ps1
powershell -ExecutionPolicy Bypass -File scripts/release.ps1
```

Atau langsung tag manual:

```powershell
git tag v0.1.0
git push origin main --tags
```

Tag yang di-push (`v*`) akan memicu `.github/workflows/release.yml` untuk
membuat rilis di GitHub sehingga pengguna mendapat rilis otomatis.

## Catatan

- Proyek ini masih berupa prototipe. Rendering halaman dan address bar
  diperkaya bertahap pada rilis berikutnya.
- Tidak ada dependensi tambahan ke AI atau jembatan eksternal selain
  `tao`, `wry`, dan runtime WebView2/WebKit yang menyediakannya.
