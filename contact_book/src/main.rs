use std::io;

fn main() {
    let mut name_contact_list: Vec<String> = Vec::new();
    let mut number_contact_list: Vec<String> = Vec::new();

    let guide_list: [&str; 8] = [
        "[1] add contact",
        "[2] show contacts",
        "[3] delete contact",
        "[4] search contact",
        "[5] display number of contacts",
        "[6] checking if the booklet is empty",
        "[7] delete all contacts",
        "[8] exit",
    ];
    println!("Greetings, and welcome to the smart contact book.");

    let mut i: usize = 0;
    while i < guide_list.len() {
        println!("{}", guide_list[i]);
        i += 1;
    }
    loop {
        println!("How can I help you?");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Reading your input has failed");

        let number = match input.trim().parse::<i32>() {
            Ok(value) => value,
            Err(_) => {
                println!("Please enter a valid number.");
                continue;
            }
        };

        match number {
            1 => {
                println!("Enter the name of the contact you wish to save in the phonebook:");

                let mut name = String::new();
                io::stdin()
                    .read_line(&mut name)
                    .expect("Reading your name has failed");

                println!("Enter the contact number you wish to save in the phonebook:");
                let mut ph_number = String::new();
                io::stdin()
                    .read_line(&mut ph_number)
                    .expect("Reading your phone number has failed");

                if name.trim().is_empty() || ph_number.trim().is_empty() {
                    eprintln!("The name & number cannot be empty. Please try again.");
                } else {
                    name_contact_list.push(name.trim().to_string());
                    number_contact_list.push(ph_number.trim().to_string());
                    println!("Saved successfully");
                }
            }
            2 => {
                println!("Your contact list is as follows:");
                if number_contact_list.len() != name_contact_list.len() {
                    eprintln!("The number of indices is not equal, and your data is incomplete");
                } else {
                    for i in 0..name_contact_list.len() {
                        if name_contact_list[i].is_empty() {
                            eprintln!("The entered list is incomplete and cannot be printed.");
                        } else {
                            print!("[{}]", i);
                            println!(
                                "name:{},number:{}",
                                name_contact_list[i], number_contact_list[i]
                            );
                        }
                    }
                }
            }
            3 => {
                println!("Select the contact you want to delete:");

                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .expect("Reading your input has failed");

                let number: usize = input
                    .trim()
                    .parse()
                    .expect("Your input is incorrect; please use integers");

                if name_contact_list.len() != number_contact_list.len() {
                    eprintln!(
                        "The entered number is greater than the length of the list; please try again"
                    );
                } else {
                    if number >= name_contact_list.len() {
                        eprintln!(
                            "The number of indices is not equal, and your data is incomplete"
                        );
                    } else {
                        name_contact_list.remove(number);
                        number_contact_list.remove(number);

                        println!("Deletion completed successfully.")
                    }
                }
            }
            4 => {
                println!("Enter the contact's name so I can help you find it:");

                let mut name = String::new();
                io::stdin()
                    .read_line(&mut name)
                    .expect("Reading your name has failed");

                if name.trim().is_empty() {
                    eprintln!("The name cannot be empty. Please try again.");
                } else {
                    let mut found = false;
                    for (index, input) in name_contact_list.iter().enumerate() {
                        if name.trim() == input {
                            println!(
                                "The intended contact has been found:NAME:{},NUMBER:{}",
                                input, number_contact_list[index]
                            );
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        eprintln!("The intended contact was not found.");
                    }
                }
            }
            5 => {
                println!("Number of your contacts:{}", name_contact_list.len())
            }
            6 => {
                if name_contact_list.is_empty() {
                    println!("Your contact list is empty");
                } else {
                    println!("You have contacts in your contact book.");
                }
            }
            7 => {
                print!("Are you sure about deleting your contacts?");
                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .expect("Reading your input has failed");

                if input.trim().eq_ignore_ascii_case("yes") {
                    name_contact_list.clear();
                    number_contact_list.clear();

                    println!("All contacts were successfully deleted");
                } else if input.trim().eq_ignore_ascii_case("no") {
                    println!("The elimination of the booklet has been cancelled.")
                } else {
                    println!("Invalid input; please try again");
                }
            }
            8 => {
                println!("Goodbye");
                break;
            }

            _ => println!("Invalid input; please try again"),
        }
    }
}
