fn variable_declaration() {
    let name: &str = "John Doe";
    let age: i32 = 26;
    let is_developer = true;

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Is Developer: {is_developer}");
}

fn variable_mutability() {
    let mut score = 80;
    println!("Before: {score}");

    score = 90;
    println!("After: {score}");

    let mut balance = 100_000;
    println!("Initial balance: {balance}");

    balance += 50_000;
    println!("After top-up: {balance}");

    balance = balance - 25_000;
    println!("After payment: {balance}");
}

fn declaration_witout_initialization() {
    let age: i32;

    age = 27;

    println!("age: {age}");
}

fn constants() {
    const MAX_LOGIN_ATTEMPTS: u32 = 5;
    const ADMIN_FEE: i32 = 2_500;

    println!("Max login attempts: {MAX_LOGIN_ATTEMPTS}");
    println!("Admin fee: {ADMIN_FEE}");
}

fn shadowing() {
    let score = 80;
    println!("First: {score}");

    let score = 90;
    println!("Second: {score}");

    let score = score + 10;
    println!("Third: {score}");

    // Shadowing allows changing the type of the variable
    let score = "100";
    println!("Fourth: {score}");

    let username = "   john_doe   ";
    let username = username.trim();
    let username = username.len();

    println!("Username length: {username}");
}

fn variable_scope() {
    let outer = 100;

    {
        let inner = 200;

        println!("Outer: {outer}");
        println!("Inner: {inner}");
    }

    println!("Outer: {outer}");
    // println!("Inner: {inner}"); //  inner is not accessible here, it is out of scope
}

fn shadowing_with_scope() {
    let x = 10;

    println!("Before block: {x}");

    {
        let x = x * 2;

        println!("Inside block: {x}");
    }

    println!("After block: {x}");
}

fn exercise_1() {
    println!("==============================");
    println!("DEVELOPER PROGRAM");
    println!("==============================");

    let name: &str = "John Doe";
    let age: i32 = 26;
    let role: &str = "Software Developer";
    let experience: &str = "5 years";
    let is_active: bool = true;

    println!("Name: {name}");
    println!("Age: {age}");
    println!("Role: {role}");
    println!("Experience: {experience}");
    println!("Is Active: {is_active}");

    println!("==============================");
}

fn exercise_2() {
    let mut balance: i32 = 100_000;
    println!("Initial balance: {balance}");

    balance += 50_000;
    println!("After top-up: {balance}");

    balance -= 30_000;
    println!("After payment: {balance}");

    balance += 20_000;
    println!("After second top-up: {balance}");

    const ADMIN_FEE: i32 = 2_500;
    println!("Admin fee: {ADMIN_FEE}");

    balance -= ADMIN_FEE;
    println!("Final balance: {balance}");
}

fn exercise_3() {
    const MINUTES_PER_HOUR: i32 = 60;
    const SECONDS_PER_MINUTE: i32 = 60;
    const STUDY_HOURS_PER_DAY: i32 = 2;
    const STUDY_DAYS: i32 = 30;

    let total_hours = STUDY_HOURS_PER_DAY * STUDY_DAYS;
    let total_minutes = total_hours * MINUTES_PER_HOUR;
    let total_seconds = total_minutes * SECONDS_PER_MINUTE;

    println!("Study hours per day: {STUDY_HOURS_PER_DAY}");
    println!("Study days: {STUDY_DAYS}");
    println!("Total hours: {total_hours}");
    println!("Total minutes: {total_minutes}");
    println!("Total seconds: {total_seconds}");
}

fn exercise_4() {
    let value = 10;
    println!("Initial value: {value}");

    let value = value * 2;
    println!("After multiplication: {value}");

    let value = value + 5;
    println!("After addition: {value}");

    let value = "Completed";
    println!("Final value: {value}");
}

fn exercise_5() {
    let number = 10;
    println!("Outer scope number: {number}");

    {
        let number = number * 2;
        println!("First inner scope: {number}");

        {
            let number = number + 10;
            println!("Second inner scope: {number}");
        }

        println!("Back to first inner scope: {number}");
    }

    println!("Back to outer scope: {number}");
}

const ADMIN_FEE: i32 = 2_500;

fn exercise_6() {
    let mut balance: i32 = 100_000;

    balance += 50_000;

    let status = "Pending";
    println!("status: {status}");
    let status = true;

    {
        let transaction_id = 1001;
        println!("Transaction ID: {transaction_id}");
    }

    println!("Balance: {balance}");
    println!("Admin fee: {ADMIN_FEE}");
    println!("Status: {status}");
}

fn main() {
    variable_declaration();
    variable_mutability();
    declaration_witout_initialization();
    constants();
    shadowing();
    variable_scope();
    shadowing_with_scope();

    exercise_1();
    exercise_2();
    exercise_3();
    exercise_4();
    exercise_5();
    exercise_6();
}
