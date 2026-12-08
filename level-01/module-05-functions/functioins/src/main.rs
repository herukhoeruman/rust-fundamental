// // exercise 1
// fn add(a: i32, b: i32) -> i32 {
//     a + b
// }

// fn subtract(a: i32, b: i32) -> i32 {
//     a - b
// }

// fn multiply(a: i32, b: i32) -> i32 {
//     a * b
// }

// fn divide(a: f64, b: f64) -> f64 {
//     a / b
// }

// fn main() {
//     let addiction = add(20, 6);
//     let subtraction = subtract(20, 6);
//     let multiplication = multiply(20, 6);
//     let division = divide(20.0, 6.0);

//     println!("Addiction: {}", addiction);
//     println!("Subtraction: {}", subtraction);
//     println!("Multiplication: {}", multiplication);
//     println!("Division: {:.2}", division);
// }

// //exercise 2
// fn print_profile(
//     name: &str,
//     age: u8,
//     role: &str,
//     experience_years: u8,
//     monthly_salary: u64,
//     is_active: bool,
// ) {
//     let annual_salary = monthly_salary * 12;

//     println!("==============================");
//     println!("DEVELOPER PROFILE");
//     println!("==============================");
//     println!("Name: {}", name);
//     println!("Age: {}", age);
//     println!("Role: {}", role);
//     println!("Experience Years: {}", experience_years);
//     println!("Monthly Salary: Rp{}", monthly_salary);
//     println!("Active: {}", is_active);
//     println!("Annual Salary: Rp{}", annual_salary);
//     println!("==============================");
// }

// fn main() {
//     print_profile("John Doe", 26, "Software Developer", 5, 8500000, true);
// }

// // exercise 3
// fn main() {
//     let base_salary: u64 = 8500000;

//     let final_salary = {
//         let transport_allowance: u64 = 500000;
//         let meal_allowance: u64 = 750000;
//         let deduction: u64 = 250000;

//         base_salary + transport_allowance + meal_allowance - deduction
//     };

//     println!("Base Salary: Rp{}", base_salary);
//     println!("Final Salary: Rp{}", final_salary);
// }

// //exercise 4
// fn calculate_transaction(amount: u64, admin_fee: u64, discount: u64) -> (u64, u64) {
//     let sub_total = amount + admin_fee;
//     let total_payment = sub_total - discount;

//     (sub_total, total_payment)
// }

// fn main() {
//     let amount: u64 = 100000;
//     let admin_fee: u64 = 2500;
//     let discount: u64 = 5000;

//     let (sub_total, total_payment) = calculate_transaction(amount, admin_fee, discount);

//     println!("Amount: Rp{}", amount);
//     println!("Admin Fee: Rp{}", admin_fee);
//     println!("Discount: Rp{}", discount);
//     println!("Sub Total: Rp{}", sub_total);
//     println!("Total Payment: Rp{}", total_payment);
// }

// //exercise 5
// fn calculate_total(scores: [u32; 5]) -> u32 {
//     scores.iter().sum()
// }

// fn calculate_average(scores: [u32; 5]) -> f64 {
//     let total = calculate_total(scores);
//     total as f64 / scores.len() as f64
// }

// fn main() {
//     let scores: [u32; 5] = [85, 90, 88, 95, 92];

//     let total = calculate_total(scores);
//     let average = calculate_average(scores);

//     println!("Scores: {:?}", scores);
//     println!("Total Score: {}", total);
//     println!("Average Score: {:.2}", average);
// }

//exercise 6
fn calculate_subtotal(price: u64, qty: u32) -> u64 {
    price * u64::from(qty)
}

fn calculate_discount(subtotal: u64, discount_percentage: u64) -> u64 {
    subtotal * discount_percentage / 100
}

fn calculate_admin_fee() -> u64 {
    2500
}

fn calculate_total_payment(price: u64, qty: u32, discount_percentage: u64) -> u64 {
    let subtotal = calculate_subtotal(price, qty);
    let discount = calculate_discount(subtotal, discount_percentage);
    let admin_fee = calculate_admin_fee();

    subtotal - discount + admin_fee
}

fn main() {
    let price: u64 = 150000;
    let qty: u32 = 3;
    let discount_percentage: u64 = 10;

    let total_payment = calculate_total_payment(price, qty, discount_percentage);

    println!("==============================");
    println!("PAYMENT SUMMARY");
    println!("==============================");

    println!("Price: Rp{}", price);
    println!("Quantity: {}", qty);
    println!("Discount Percentage: {}%", discount_percentage);
    println!("Total Payment: Rp{}", total_payment);

    println!("==============================");
}
