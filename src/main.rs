use sy_hello::{say_goodbye, say_goodbye_to_everyone, say_hello, say_hello_to_everyone};

fn main() {
    let result = say_hello("Ibrohim");
    println!("{}", result);
    let result = say_goodbye("Ibrohim");
    println!("{}", result);
    let result = say_goodbye_to_everyone();
    println!("{}", result);
    let result = say_hello_to_everyone();
    println!("{}", result);
    hello::say_hello();
    bye::say_bye();
}

#[test]
fn test_uuid() {
    use uuid::Uuid;

    let id = Uuid::new_v4().to_string();
    println!("{}", id);
}
