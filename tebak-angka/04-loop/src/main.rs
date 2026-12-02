use std::io;

fn main() {
    let angka_rahasia: i32 = 42;

    loop {
        println!("tebak angkanya!");
        println!("ketik tebakanmu");

        let mut tebakan = String::new();

        io::stdin()
            .read_line(&mut tebakan)
            .expect("gagal membaca input");

        let tebakan: i32 = tebakan.trim().parse().expect("Masukkan angka!");

        println!("tebakanmu : {}", tebakan);

        if tebakan < angka_rahasia {
            println!("kekecilan!");
        } else if tebakan > angka_rahasia {
            println!("kegedean!");
        } else {
            println!("benar!");
            break;
        }
    }
}
