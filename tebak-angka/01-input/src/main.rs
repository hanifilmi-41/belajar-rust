use std::io;

fn main() {
    println!("tebak angkanya!");
    println!("ketik tebakanmu");

    let mut tebakan = String::new();

    io::stdin()
        .read_line(&mut tebakan)
        .expect("gagal membaca input");

    println!("tebakanmu : {}", tebakan);
}
