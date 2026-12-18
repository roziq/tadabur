# Tadabur Qur'ani (PWA)

Aplikasi web progresif (PWA) ringan untuk membaca, mencari, dan mentadaburi ayat Al-Qur'an per kata dengan bantuan integrasi prompt Gemini.

## Isi Folder

- `index.html` — halaman utama aplikasi
- `manifest.webmanifest` — metadata aplikasi (nama, ikon, tampilan)
- `sw.js` — service worker untuk cache offline
- `icons/` — ikon aplikasi (`icon-192.png`, `icon-512.png`, `icon-maskable-512.png`, `apple-touch-icon.png`)

## Fitur

- **Ayat acak & navigasi ayat:** tekan tombol **Ayat lain** untuk memuat ayat acak, atau gunakan tombol panah kiri/kanan di bar bawah untuk mundur/maju 1 ayat (lintas surah otomatis, termasuk dari `1:1` ↔ `114:6`). Aplikasi otomatis menyimpan ayat terakhir yang dibuka.
- **Tadabur Gemini:** menyalin prompt tadabur ayat (tafsir, asbabun nuzul, mufradat, nahwu/sharaf, dan hikmah) lalu membuka Gemini untuk ditempel.
- **Arti per kata:** ketuk ayat untuk menampilkan arti tepat di bawah tiap kata; ketuk lagi untuk kembali ke tampilan ayat biasa.
- **Kemunculan kata & Kata Gemini:** saat arti per kata terbuka, ketuk salah satu kata untuk mencari kemunculannya di seluruh Al-Qur'an via API Quran.com. Dari panel tersebut, ketuk ayat hasil pencarian untuk membukanya, atau tekan **Kata Gemini** untuk menyalin prompt akar kata (*jidzr*), bentuk kata lain, serta nahwu & sharaf lalu membuka Gemini.
- **Cari ayat (ikon kaca pembesar):**
  - kata kunci bahasa Indonesia (mis. *sabar*)
  - nomor surah:ayat (mis. `2:255`)
  - pilih surah dan ayat langsung, lalu tekan **Buka**
- **Riwayat ayat (ikon jam):** daftar ayat yang pernah dibuka tanpa duplikat, dilengkapi pagination per 20 ayat, waktu akses, tombol buka ulang, dan tombol **Hapus**.
- **Mode terang / gelap:** sesuaikan tampilan agar nyaman dibaca kapan saja.
- **Tentang aplikasi (ikon informasi):** ringkasan fitur, panduan penggunaan, catatan offline/online, dan kredit pembuat (**Credit by Roziq**).

## Catatan Koneksi

Pencarian ayat, ayat acak, navigasi ayat, arti per kata, dan pencarian kemunculan kata membutuhkan koneksi internet. Tampilan dan font tetap tersimpan di cache untuk dipakai offline.

## Cara Pasang & Pakai

1. Unggah **semua isi folder** (bukan file zip-nya) ke hosting HTTPS, misalnya GitHub Pages, Vercel, Netlify, atau Cloudflare Pages.
2. Buka alamatnya di Chrome (Android) atau Safari (iPhone).
3. Pilih **"Instal aplikasi"** / **"Tambahkan ke layar utama"**.

## Pembaruan

Setiap kali mengubah `index.html`, naikkan nomor `VERSION` di `sw.js` (saat ini `tadabur-v6.2.0`) agar pembaruan langsung sampai ke perangkat pengguna.