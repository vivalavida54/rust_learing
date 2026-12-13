use std::io;
const FAHRENHEIT_OFFSET: f64 = 32.0;
const CONVERSION_FACTOR: f64 = 1.8;
fn main() {
    loop {
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("");
        let mut s = s.trim().to_string();
        let Some(last_char) = s.pop() else { continue };
        let num: f64 = match s.parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        if last_char.eq_ignore_ascii_case(&'f') {
            let num = f_c(num);
            println!("{}C", num);
            break;
        } else if last_char.eq_ignore_ascii_case(&'c') {
            let num = c_f(num);
            println!("{num}F");
            break;
        } else {
            continue;
        }
    }
}
fn f_c(num: f64) -> f64 {
    (num - FAHRENHEIT_OFFSET) / CONVERSION_FACTOR
}
fn c_f(num: f64) -> f64 {
    num + FAHRENHEIT_OFFSET * CONVERSION_FACTOR
}
