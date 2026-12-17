use std::io;

fn main() {
    let mut num = String::new();
    loop {
        num.clear();
        if io::stdin().read_line(&mut num).is_err() {
            break;
        }
        let num: u32 = match num.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("请输入有效值!");
                continue;
            }
        };
        break println!("{}", fb(num));
    }
}

fn fb(mut num: u32) -> u64 {
    let mut a: u64 = 0;
    let mut b: u64 = 1;
    while num > 0 {
        let next = a + b;
        a = b;
        b = next;
        num -= 1;
    }
    a
}
