# Tebak Angka — Game Final

Game lengkapnya: tebak angka rahasia 1–100 sampai benar.

## Cara main

```bash
cargo run
```

Ketik tebakanmu, program jawab "kekecilan!" atau "kegedean!". Terus tebak sampai muncul "benar!".

## Yang dipakai di game ini

- Input keyboard — `std::io`, `read_line`
- Ubah teks jadi angka — `.trim().parse()`
- Perbandingan — `if` / `else if` / `else`
- Loop — `loop` + `break`
- Angka acak — crate `rand`, `gen_range(1..=100)`
