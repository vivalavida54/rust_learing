#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
fn main() {
    let width = 30;
    let height = 50;
    let rect1 = (30, 50);
    let rect2 = Rectangle {
        width: 30,
        height: 50,
    };
    println!(
        "The area of the rectangle is {} square pixels.",
        area(width, height)
    );
    println!(
        "The area of the rectangle is {} square pixels.",
        area_01(rect1)
    );
    println!(
        "The area of the rectangle is {} square pixels.",
        area_02(&rect2)
    );
    println!(
        "The area of the rectangle is {rect2:#?} square pixels.",

    );
    dbg!(&rect1);
}
fn area(width: u32, height: u32) -> u32 {
    width * height
}
fn area_01(rect: (u32, u32)) -> u32 {
    rect.0 * rect.1
}
fn area_02(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}
