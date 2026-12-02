# Langkah 2 — Angka Rahasia

Program sekarang punya angka rahasia, dan tebakan diubah dari teks jadi angka.

## Yang dipelajari

- `let angka_rahasia: i32 = 42;` — angka yang harus ditebak, sementara ditulis langsung
- `.trim()` — buang enter di akhir ketikan
- `.parse()` — ubah teks jadi angka
- `let tebakan: i32 = ...` — shadowing: nama yang sama dipakai lagi dengan tipe baru
- Tipe harus sama kalau mau dibandingin: `tebakan` dan `angka_rahasia` sama-sama `i32`

> Kalau muncul warning "unused variable", itu karena `angka_rahasia` belum dipakai — bakal dipakai di langkah berikutnya.

## Coba

```bash
cargo run
```
