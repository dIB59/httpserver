use std::{fs::File, io::Read};

fn main() {
    println!("I hope I get the job!");

    let file = File::open("messages.txt");
    read_file(&mut file.unwrap());
}

const NEW_LINE_CHAR: u8 = 10;

fn read_file(file: &mut File) {
    let mut buf = [0u8; 8];
    let mut last_part: Vec<u8> = Vec::new();
    let mut current_line = "".to_owned();
    loop {
        let mut chunk = String::from_utf8(last_part.clone()).unwrap();
        last_part.clear();
        let n = file.read(&mut buf[..]).unwrap();
        let mut flag = true;
        for i in buf {
            if flag {
                chunk.push(i as char);
                if i == NEW_LINE_CHAR {
                    flag = false;
                }
            } else {
                last_part.push(i);
            }
        }
        println!("Chunk {}", chunk);
        current_line.push_str(&chunk);
        if !flag {
            println!("CURRENT LINE: {}", current_line);
            current_line.clear();
            println!(
                "LASTPART: {:?}",
                String::from_utf8(last_part.clone()).unwrap()
            );
        }
        if n == 0 {
            println!("EOF");
            break;
        };
    }
}
