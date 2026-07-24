fn main() {
    let mut x = 5;
    println!("x is {}", x);

    x = 6;
    println!("x is {}", x);

    //shadowing
    let y = 5;
    println!("y is {}", y);

    let y = y + 1;
    let y = y * 2;
    println!("y is {}", y);

    // scalars

    let age: u32 = 18; // non-negative 32-bit integer
    let num: i32 = -100; // default for numbers if you don't specify type
    let temperature: f64 = 36.6; // 64 bit floating point number for decimals
    let is_active: bool = true; // true or false
    let grade: char = 'A'; // a single character

    println!(
        "age: {}, temp: {}, active: {}, grade: {}, num: {}",
        age, temperature, is_active, grade, num
    );

    //compound type

    // tuple
    let person: (&str, u32, u32) = ("Maya", 29, 5000);
    println!(
        "{} is {} years old, has the salary {}",
        person.0, person.1, person.2
    );

    // array
    let scores: [i32; 3] = [90, 85, 100];
    println!("first score: {}", scores[0]);
}
