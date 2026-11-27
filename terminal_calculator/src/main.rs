use std::io;


fn main() {
    let mut input = String::new();
    println!("Enter the desired operation:");

    io::stdin()
        .read_line(&mut input)
        .expect("Operation could not be read");

    let mut a = String::new();
    println!("Enter the desired amount:");
    io::stdin()
        .read_line(&mut a)
        .expect("I couldn't read the number.");

    let mut b = String::new();
    println!("Enter the desired amount:");
    io::stdin()
        .read_line(&mut b)
        .expect("I couldn't read the number.");

    let number1: f64 = a.trim().parse().expect("The conversion failed!");
    let number2: f64 = b.trim().parse().expect("The conversion failed!");

    if input.trim() == "+" {
        println!("The sum of your two input numbers:{}", number1 + number2);
    } else if input.trim() == "-" {
        println!(
            "The result of subtracting two input numbers:{}",
            number1 - number2
        );
    } else if input.trim() == "*" {
        println!("Product of two input numbers:{}", number1 * number2);
    } else if input.trim() == "/" {
        println!("The result of dividing two input numbers:{}", number1 / number2);
    }else {
        println!("The input value is invalid. Please use the following values ​​for the operation input: (+, -, *, /)");
    }
}
