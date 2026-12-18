TADABUR QUR'ANI - PWA

Isi folder:
  index.html            halaman aplikasi
  manifest.webmanifest  data aplikasi (nama, ikon, fullscreen)
  sw.js                 service worker (cache offline)
  icons/                ikon aplikasi
                        (icon-192.png, icon-512.png,
                         icon-maskable-512.png, apple-touch-icon.png)

Fitur:
  - Ayat acak dengan tombol "Ayat lain"
  - Ketuk ayat untuk melihat arti per kata
  - Ketuk salah satu kata (saat arti per kata terbuka) untuk bedah SATUKATA:
    menyalin prompt siap pakai (lafaz, peta kemunculan, ayat terkait, bedah
    bahasa, tafsir, pelajaran hidup) lalu membuka claude.ai untuk ditempel
  - Cari ayat (ikon kaca pembesar):
      * kata kunci bahasa Indonesia, mis. sabar
      * nomor surah:ayat, mis. 2:255
      * pilih surah dan ayat langsung, lalu tekan "Buka"
  - Mode terang / gelap dan layar penuh
  - Simpan kartu sebagai gambar, bagikan ke WhatsApp, bahas di Gemini

Catatan: pencarian, ayat acak, arti per kata, dan bedah SATUKATA membutuhkan
internet. Tampilan dan font tetap tersimpan untuk dipakai offline.

Cara pakai:
1. Unggah SEMUA isi folder ini (bukan zip-nya) ke hosting https,
   misalnya Vercel, GitHub Pages, Netlify, atau Cloudflare Pages.
2. Buka alamatnya di Chrome (Android) atau Safari (iPhone).
3. Pilih "Instal aplikasi" / "Tambahkan ke layar utama".

Catatan: setelah mengubah index.html, naikkan nomor VERSION di sw.js
(sekarang tadabur-v2, berikutnya tadabur-v3) agar pembaruan sampai ke HP.
