struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
struct Color(i32,i32,i32);
struct Point(i32,i32,i32);
struct AlwaysEqual;
fn main() {
    let subject = AlwaysEqual;
    let mut user_1 = User {
        active: true,
        username: String::from("lux"),
        email: String::from("example@gmail.com"),
        sign_in_count: 1,
    };
    user_1.email = String::from("example@ex.com");

    let mut user_2 = build_user(String::from("eos"), String::from("vv"));
    let mut user_3 = User {
        email: String::from("ss"),
        username: String::from("ll"),
        ..user_2
    };
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    let Point(x, y, z) = origin;
    println!("xyz = {x}{y}{z}");

}
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
