use std::mem::size_of_val;

fn main() {
    let s1 = String::from("hello");

    println!("s1: {} bytes", size_of_val(&s1));

    calculate_length(&s1);
}

fn calculate_length(s: &String) -> usize {
    println!("s 指向的 String: {} bytes", size_of_val(s));
    println!("s 引用本身: {} bytes", size_of_val(&s));

    s.len()
}