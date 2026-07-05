use std::io;

fn main() {
    let mut n1 = String::new();
    let mut n2 = String::new();
    // Prints a standard question
    println!("Give two numbers");
      io::stdin()
        .read_line(&mut n1)
        .expect("Failed to read first number");
      let n1: u32 = n1.trim().parse().expect("Error");
      io::stdin()
        .read_line(&mut n2)
        .expect("Failed to read second number");
      let n2: u32 = n2.trim().parse().expect("Error");
    // Adds the sum
    let sum: u32 = n1 + n2;
    println!("The sum of {n1} and {n2} is {sum}");
    if sum > 100 {
        println!("Thats a large sum!")
    } else {
        println!("Tiny sum");
    }
}
