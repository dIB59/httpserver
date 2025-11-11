use std::{fs::File, io::Read};

fn main() {
    println!("I hope I get the job!");

    let file = File::open("messages.txt");
    read_file(&mut file.unwrap());
}

fn read_file(file: &mut File) {
    let mut buf = [0u8; 8];
    loop {
        let n = file.read(&mut buf[..]).unwrap();
        if n == 0 {
            println!("EOF");
            break;
        };
        println!("{}", String::from_utf8(buf.to_vec()).unwrap());
    }
}
