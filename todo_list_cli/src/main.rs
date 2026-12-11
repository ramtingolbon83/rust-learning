use std::io;

fn main() {
    let mut add_task_array: [String; 10] = std::array::from_fn(|_| String::new());
    let todo_list: [&str; 5] = [
        "[1] add a new task ",
        "[2] view all works",
        "[3] deleting a task",
        "[4] looking for a job",
        "[5] exit the application",
    ];
    let mut i: usize = 0;
    println!("Hello! Welcome to the task management application");

    while i < todo_list.len() {
        println!("{}", todo_list[i]);
        i += 1;
    }
    loop {
        println!("How can I help you?");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Reading your input has failed.");
        let importation: i32 = input
            .trim()
            .parse()
            .expect("Your input is invalid and cannot be converted into a number");

        if importation == 1 {
            println!("In this section, you need to enter the item you wish to add to the list:");

            let mut add_task = String::new();
            io::stdin()
                .read_line(&mut add_task)
                .expect("Failed to read the task");
            let mut status = false;
            for i in 0..add_task_array.len() {
                if add_task_array[i].is_empty() {
                    add_task_array[i] = add_task.trim().to_string();
                    status = true;
                    println!("{}", status);
                    break;
                }
            }
            if status == false {
                eprintln!(
                    "We have reached the array's capacity limit; one item must be removed. The number of stored items is 10."
                )
            }
        } else if importation == 2 {
            println!("Your list of tasks is currently as follows:");
            let mut i = 0;
            let mut j = 0;
            while i < add_task_array.len() {
                print!("[{}] ", j);
                println!("{}", add_task_array[i]);
                i += 1;
                j += 1;
            }
        } else if importation == 3 {
            println!(
                "In this section of the program, you can remove the desired item from the list (Warning: once deleted, the data cannot be recovered)"
            );
            println!("Enter the index of the item you wish to remove:");

            let mut delet_task = String::new();
            io::stdin()
                .read_line(&mut delet_task)
                .expect("Failed to read the index for deletion.");
            let index_delet_task: usize = delet_task
                .trim()
                .parse()
                .expect("Please enter a valid number.");

            if index_delet_task >= add_task_array.len() {
                println!("The entered number is not valid (choose from 0 to 9)");
            } else {
                if add_task_array[index_delet_task].is_empty() {
                    println!("This index is empty and does not need to be deleted.");
                } else {
                    add_task_array[index_delet_task] = String::new();
                }
            }
        } else if importation == 4 {
            println!("Enter the index of the desired item to view it:");
            let mut job_search = String::new();
            io::stdin()
                .read_line(&mut job_search)
                .expect("Failed to read the index for search.");
            let job_search_index: usize = job_search
                .trim()
                .parse()
                .expect("Please enter a valid number.");

            if job_search_index >= add_task_array.len() {
                println!("Invalid index!");
            } else {
                let item = &add_task_array[job_search_index];
                println!("{}", item);
            }
        } else if importation == 5 {
            println!("Goodbye");
            break;
        } else {
            println!("The entered number is not within the specified range; please try again")
        }
    }
}
