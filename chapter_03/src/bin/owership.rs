use std::any::Any;

fn main() {
    let s = "hello";
    println!("{s}");
    let mut s = String::from("hello");
    s.push_str(", world!");
    println!("{s}");
    let x = 5;
    let y = x;
    let s1 = String::from("hello");
    let s2 = s1;
    // s1作用域free
    // println!("{s1}");
    println!("{s2}");
    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!");
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");

    let s = String::from("hello"); // s 进入作用域

    takes_ownership(&s); // s 的值移动到函数里 ...
    // ... 所以到这里不再有效
    println!("{s}");

    let x = 5; // x 进入作用域

    makes_copy(x); // 因为 i32 实现了 Copy trait，
    // x 不会移动到函数里，
    // 所以之后仍然可以使用 x


    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}
fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() 返回字符串的长度

    (s, length)
}

fn takes_ownership(some_string: &String) {
    // some_string 进入作用域
    println!("{some_string}");
} // 这里，some_string 移出作用域并调用 `drop` 方法。
// 占用的内存被释放

fn makes_copy(some_integer: i32) {
    // some_integer 进入作用域
    println!("{some_integer}");
} // 这里，some_integer 移出作用域。没有特殊之处
