use std::{fs::File, io::Read};

fn main() {
    println!("I hope I get the job!");

    let file = File::open("messages.txt");
    read_file(&mut file.unwrap());
}

const NEW_LINE_CHAR: u8 = 10;

fn read_file(file: &mut File) {
    let mut buf = [0u8; 8];
    let mut current_line = "";
    let mut last_part: Vec<u8> = Vec::new();

    loop {
        String::from_utf8(last_part.clone())
            .unwrap()
            .push_str(current_line);
        let n = file.read(&mut buf[..]).unwrap();
        let mut flag = true;
        for i in buf {
            if flag {
                if i == NEW_LINE_CHAR {
                    flag = false;
                }
                last_part.push(i);
            }
        }

        if n == 0 {
            println!("EOF");
            break;
        };
        println!("{}", current_line);
    }
}
