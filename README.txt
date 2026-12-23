TADABUR QUR'ANI - PWA

Isi folder:
  index.html            halaman aplikasi
  manifest.webmanifest  data aplikasi (nama, ikon, tampilan aplikasi)
  sw.js                 service worker (cache offline)
  icons/                ikon aplikasi
                        (icon-192.png, icon-512.png,
                         icon-maskable-512.png, apple-touch-icon.png)

Fitur:
  - Ayat acak dengan tombol "Ayat lain" (menyimpan ayat terakhir yang dibuka)
  - Tadabur Gemini: menyalin prompt tadabur ayat (tafsir, asbabun nuzul,
    mufradat, nahwu/sharaf, hikmah) lalu membuka Gemini untuk ditempel
  - Arti per kata: ketuk ayat untuk menampilkan arti tepat di bawah tiap kata,
    ketuk lagi untuk kembali ke tampilan ayat biasa
  - Kemunculan kata & Kata Gemini: ketuk salah satu kata (saat arti per kata
    terbuka) untuk mencari kemunculannya di seluruh Al-Qur'an via API
    Quran.com. Dari panel tersebut, Anda bisa mengetuk ayat hasil pencarian
    atau menekan "Kata Gemini" untuk menyalin prompt akar kata (jidzr),
    bentuk kata lain, serta nahwu & sharaf lalu membuka Gemini
  - Cari ayat (ikon kaca pembesar):
      * kata kunci bahasa Indonesia, mis. sabar
      * nomor surah:ayat, mis. 2:255
      * pilih surah dan ayat langsung, lalu tekan "Buka"
  - Riwayat ayat (ikon jam): daftar ayat yang pernah dibuka (tanpa duplikat,
    dengan pagination per 20 ayat, waktu akses, tombol buka ulang, dan tombol
    "Hapus")
  - Mode terang / gelap dan tombol keluar aplikasi

Catatan: pencarian ayat, ayat acak, arti per kata, dan pencarian kemunculan
kata membutuhkan internet. Tampilan dan font tetap tersimpan untuk dipakai
offline.

Cara pakai:
1. Unggah SEMUA isi folder ini (bukan zip-nya) ke hosting https,
   misalnya Vercel, GitHub Pages, Netlify, atau Cloudflare Pages.
2. Buka alamatnya di Chrome (Android) atau Safari (iPhone).
3. Pilih "Instal aplikasi" / "Tambahkan ke layar utama".

Catatan: setelah mengubah index.html, naikkan nomor VERSION di sw.js
(sekarang tadabur-v6.0.0) agar pembaruan sampai ke HP.

VERSI RUST (6.3)
  Riwayat, pembacaan surah:ayat, dan pembersihan harakat ada di src/lib.rs.
  Unggah juga folder pkg/. Build ulang:
    cargo build --release --target wasm32-unknown-unknown
    wasm-bindgen --target no-modules --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/tadabur.wasm
  (wasm-bindgen-cli versi 0.2.100)
