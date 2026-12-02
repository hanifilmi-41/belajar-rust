# Langkah 1 — Input

Program bisa baca ketikan dari keyboard, terus nampilin balik.

## Yang dipelajari

- `use std::io;` — manggil fitur baca input dari keyboard
- `String::new()` — bikin wadah teks kosong
- `let mut` — wadahnya harus `mut` karena isinya diisi belakangan
- `io::stdin().read_line(&mut tebakan)` — baca satu baris ketikan, simpan ke `tebakan`
- `.expect(...)` — pesan kalau bacanya gagal

## Coba

```bash
cargo run
```

Ketik satu angka, program akan nampilin balik tebakanmu.
