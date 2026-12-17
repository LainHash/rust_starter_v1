fn main() {
    println!("Hello, world!");
    my_profile("Ha", 21, true);

    let number_a: i32 = 11;
    let number_b: i32 = 2;
    println!("{} + {} = {}", number_a, number_b, add(number_a, number_b));
    println!(
        "{} * {} = {}",
        number_a,
        number_b,
        multiply(number_a, number_b)
    );
}

fn my_profile(name: &str, age: i32, gender: bool) {
    println!(
        "Hi, I am {}, I am {} years old, my gender is {}.",
        name,
        age,
        if gender { "Male" } else { "Female" }
    )
}

fn add(number_a: i32, number_b: i32) -> i32 {
    return number_a + number_b;
}

fn multiply(number_a: i32, number_b: i32) -> i32 {
    return number_a * number_b;
}
