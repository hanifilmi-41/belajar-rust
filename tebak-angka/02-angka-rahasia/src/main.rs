use std::io;

fn main() {
    let angka_rahasia: i32 = 42;

    println!("tebak angkanya!");
    println!("ketik tebakanmu");

    let mut tebakan = String::new();

    io::stdin()
        .read_line(&mut tebakan)
        .expect("gagal membaca input");

    let tebakan: i32 = tebakan.trim().parse().expect("Masukkan angka!");

    println!("tebakanmu : {}", tebakan);
}
