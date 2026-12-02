# Langkah 5 — Angka Acak

Angka rahasia sekarang acak 1–100 tiap kali program dijalankan. Ini game lengkapnya.

## Yang dipelajari

- Crate `rand` — library dari luar, ditambah di `Cargo.toml`: `rand = "0.8"`
- `use rand::Rng;`
- `rand::thread_rng().gen_range(1..=100)` — angka acak dari 1 sampai 100
- Jalankan pakai `cargo run`, bukan tombol ▶ — soalnya ▶ pakai `rustc` langsung dan nggak kenal crate dari luar
- Simpan dulu file-nya (Ctrl+S) sebelum `cargo run`, kalau nggak cargo jalanin versi lama

## Coba

```bash
cargo run
```

Tebak sampai muncul "benar!". Jalankan lagi — angkanya pasti beda.
