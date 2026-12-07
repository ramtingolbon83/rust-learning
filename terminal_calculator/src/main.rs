use std::io;

fn main() {
    loop {
        let mut a = String::new();
        println!("Enter the desired number:(1 or 2)");
        io::stdin()
            .read_line(&mut a)
            .expect("I couldn't read the number.");

        let number: i64 = a.trim().parse().expect("The conversion failed!");

        if number == 1 {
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
                if number2 == 0.0 {
                    eprintln!("Division is not possible")
                } else {
                    println!(
                        "The result of dividing two input numbers:{}",
                        number1 / number2
                    );
                }
            } else {
                println!(
                    "The input value is invalid. Please use the following values ​​for the operation input: (+, -, *, /)"
                );
            }
        } else if number == 2 {
            let mut input = String::new();
            println!("To calculate the area of ​​the desired shape, enter its name:");
            io::stdin()
                .read_line(&mut input)
                .expect("An error occurred while reading the line; please try again!");
            if input.trim() == "circle" {
                let mut a = String::new();
                println!("Enter the desired radius length:");
                io::stdin().read_line(&mut a).expect(
                    "We encountered an issue reading the side length/radius value you specified.",
                );
                let radius: f64 = a.trim().parse().expect("The conversion failed!");

                let answer = area(input.trim(), 0.0, radius);
                println!("Calculated area: {}", answer);

                continue;
            } else if input.trim() == "rectangle" {
                let mut a = String::new();
                println!("Enter the desired side length:");
                io::stdin().read_line(&mut a).expect(
                    "We encountered an issue reading the side length/radius value you specified.",
                );

                let mut b = String::new();
                println!("Enter the desired side length:");
                io::stdin().read_line(&mut b).expect(
                    "We encountered an issue reading the side length/radius value you specified.",
                );

                let number1: f64 = a.trim().parse().expect("The conversion failed!");
                let number2: f64 = b.trim().parse().expect("The conversion failed!");

                let answer = area(input.trim(), number1, number2);

                println!("Calculated area: {}", answer);

            } else {
                eprintln!("The entered value is not supported.");
                continue;
            }
        } else {
            break;
        }
    }
}

fn area(input: &str, number1: f64, number2: f64) -> f64 {
    match input {
        "rectangle" => number1 * number2,
        "circle" => std::f64::consts::PI * number2.powf(2.0),

        _ => 0.0,
    }
}
