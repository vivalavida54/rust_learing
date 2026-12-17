enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
impl Message {
    fn call(&self) {}
}
fn main() {
    let m = Message::Write(String::from("Hello"));
    let m = Message::Move { x: 22, y: 22 };
    let m = Message::Quit;
    let m = Message::ChangeColor(33, 33, 33);
    m.call();


    let four = IpAddr::V4;
    let six = IpAddr::V6;
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));

    let some_number = Some(5);
    let some_char = Some('e');
    let absent_number: Option<i32> =None;
    
}