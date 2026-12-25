agen.md - Catatan Proyek ATrium Browser
Penulis: Ayzmi
Tanggal mulai: Desember 2026

Tujuan proyek
Membuat browser sendiri yang ringan dan modern, ditulis dalam bahasa Rust.
Browser ini dibuat dari nol untuk dipakai sehari-hari, bukan sekadar contoh
belajar yang menghabiskan waktu.

Arsitektur
- Bahasa utama: Rust (edition 2021)
- Jendela dan event loop: tao
- Rendering halaman web: wry (WebView2 di Windows, WebKit di macOS)
- File modul tab: src/tabs.rs (multi-tab masih direncanakan untuk rilis berikutnya)
- Entry point: src/main.rs

Halaman awal yang ditampilkan saat pertama kali dijalankan:
https://example.com

Cara menjalankan
1. Pastikan runtime WebView2 tersedia (ada di Windows terbaru).
2. Jalankan `cargo run` dari folder proyek.
3. Buka address bar dengan `Ctrl+L` atau `Alt+D`, ketik alamat, lalu tekan `Enter`.

Cara membangun dan menguji
- `cargo build`
- `cargo check`
- `cargo test`

Cara rilis dan tag
- Versi disimpan di bagian [package] di Cargo.toml
- `scripts/bump-version.ps1` untuk mengulang nomor versi
- `scripts/release.ps1` untuk commit, membuat tag (mis. v0.1.0), dan push ke GitHub
- Tag yang di-push dengan awalan v (misalnya v0.1.0) akan memicu
  `.github/workflows/release.yml` agar GitHub otomatis membuat rilis

Catatan kecil
- Proyek ini berawalan ATrium dan belum menyertakan fitur lengkap seperti
  bookmark, ekstensi, atau multi-tab seperti Chrome.
- Semua kode dirancang sederhana supaya mudah dikembangkan oleh siapa saja
  yang tertarik menjadi kontributor.
