use std::io::{self, Write};

fn main() {
    let secret: u32 = rand::random_range(1..=100);

    loop {
        print!("Đoán số (1-100): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let Ok(guess) = input.trim().parse::<u32>() else {
            println!("Hãy nhập một số!");
            continue;
        };

        match guess.cmp(&secret) {
            std::cmp::Ordering::Less => println!("Lớn hơn nữa"),
            std::cmp::Ordering::Greater => println!("Nhỏ hơn nữa"),
            std::cmp::Ordering::Equal => {
                println!("Chính xác!");
                break;
            }
        }
    }
}
