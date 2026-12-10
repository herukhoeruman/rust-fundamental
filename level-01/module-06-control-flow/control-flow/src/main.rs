// //exercise 1
// fn main() {
//     let a: i32 = 20;
//     let b: i32 = 6;

//     let addition = a + b;
//     let subtraction = a - b;
//     let multiplication = a * b;
//     let division = a / b;
//     let remainder = a % b;
//     let is_a_greater_than_b = a > b;
//     let is_a_equal_to_b = a == b;
//     let are_positive_numbers = a > 0 && b > 0;

//     println!(" ===== CALCULATOR =====");
//     println!("Addition: {}", addition);
//     println!("Subtraction: {}", subtraction);
//     println!("Multiplication: {}", multiplication);
//     println!("Division: {}", division);
//     println!("Remainder: {}", remainder);
//     println!("A is greater than B: {}", is_a_greater_than_b);
//     println!("A equals B: {}", is_a_equal_to_b);
//     println!("Both numbers are positive: {}", are_positive_numbers);
// }

// //exercise 2
// fn main() {
//     let score: u32 = 85;
//     println!("Score: {}", score);

//     if score >= 90 && score <= 100 {
//         println!("Grade: A");
//     } else if score >= 80 && score < 90 {
//         println!("Grade: B");
//     } else if score >= 70 && score < 80 {
//         println!("Grade: C");
//     } else if score >= 60 && score < 70 {
//         println!("Grade: D");
//     } else if score < 60 {
//         println!("Grade: F");
//     } else {
//         println!("Invalid score");
//     }
// }

// // exercise 3
// fn main() {
//     let balance: u64 = 500_000;
//     let transaction_amount: u64 = 150_000;
//     let is_account_active = true;
//     let is_verified = true;

//     let sufficient_balance = balance >= transaction_amount;
//     let transaction_eligible = is_account_active && is_verified && sufficient_balance;

//     println!("===== TRANSACTION CHECK =====");
//     println!("Account Active: {}", is_account_active);
//     println!("Verified: {}", is_verified);
//     println!("Sufficient Balance: {}", sufficient_balance);
//     println!("Transaction Eligible: {}", transaction_eligible);
// }

// //exercise 4
// fn main() {
//     let transaction_amount: u64 = 250_000;
//     let admin_fee = if transaction_amount < 100_000 {
//         2_500
//     } else if transaction_amount >= 100_000 && transaction_amount <= 500_000 {
//         1_500
//     } else {
//         0
//     };

//     println!("Transaction Amount: {}", transaction_amount);
//     println!("Admin Fee: {}", admin_fee);
// }

// //exercise 5
// fn main() {
//     let username = "admin";
//     let password = "secret123";

//     let input_username = "admin";
//     let input_password = "secret123";

//     if input_username == username {
//         if input_password == password {
//             println!("Login successful!");
//         } else {
//             println!("Invalid password.");
//         }
//     } else {
//         println!("Invalid username.");
//     }
// }

//exercise 6
fn main() {
    let score: u32 = 85;

    let grade = if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else {
        "F"
    };

    println!("Grade: {}", grade);

    let age = 26;

    if age >= 18 {
        println!("Adult");
    }

    let is_active = true;

    if is_active {
        println!("Account active");
    }
}
