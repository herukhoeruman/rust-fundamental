// fn main() {
//     let age = 26;
//     let price = 15_000;
//     let height = 165.5;
//     let is_active = true;
// }

// fn main() {
//     println!("i8 min: {}", i8::MIN);
//     println!("i8 max: {}", i8::MAX);

//     println!("u8 min: {}", u8::MIN);
//     println!("u8 max: {}", u8::MAX);

//     println!("i32 max: {}", i32::MAX);
// }

// fn main() {
//     println!("==============================");
//     println!("DEVELOPER PROFILE");
//     println!("==============================");

//     let name: &str = "John Doe";
//     let age: u8 = 26;
//     let salary: &str = "Rp8500000";
//     let rating: f32 = 4.5;
//     let is_active: bool = true;
//     let grade: char = 'A';

//     println!("Name: {}", name);
//     println!("Age: {}", age);
//     println!("Salary: {}", salary);
//     println!("Rating: {}", rating);
//     println!("Active: {}", is_active);
//     println!("Grade: {}", grade);

//     println!("==============================");
// }

// fn main() {
//     let initial_value: u8 = 250;

//     println!("i8: {} to {}", i8::MIN, i8::MAX);
//     println!("u8: {} to {}", u8::MIN, u8::MAX);
//     println!("i16: {} to {}", i16::MIN, i16::MAX);
//     println!("u16: {} to {}", u16::MIN, u16::MAX);

//     println!("Initial value: {initial_value}");
//     println!("Checked: {:?}", initial_value.checked_add(10));
//     println!("Wrapping: {}", initial_value.wrapping_add(10));
//     println!("Saturating: {}", initial_value.saturating_add(10));
//     println!("Overflowing: {:?}", initial_value.overflowing_add(10));
// }

// // exercise 3
// fn main() {
//     let first_score: u32 = 85;
//     let second_score: u32 = 90;
//     let third_score: u32 = 88;

//     let total_score: u32 = first_score + second_score + third_score;
//     let average_score: f32 = (first_score + second_score + third_score) as f32 / 3.0;

//     println!("First Score: {}", first_score);
//     println!("Second Score: {}", second_score);
//     println!("Third Score: {}", third_score);
//     println!("Total Score: {}", total_score);
//     println!("Average Score: {:.2}", average_score);
// }

// // exercise 4
// fn main() {
//     let mut transaction: (&str, u64, u64, bool) = ("TRX001", 100000, 2500, false);

//     println!("Transaction ID: {}", transaction.0);
//     println!("Amount: {}", transaction.1);
//     println!("Admin fee: {}", transaction.2);
//     println!("Initial paid status: {}", transaction.3);

//     transaction.3 = true;
//     let total_payment: u64 = transaction.1 + transaction.2;

//     println!("Total payment: {}", total_payment);
//     println!("Final paid status: {}", transaction.3);
// }

// exercise 5
// fn main() {
//     let mut prices: [u32; 5] = [15000, 25000, 10000, 30000, 20000];

//     println!("Initial prices: {:?}", prices);
//     println!("Total Products: {}", prices.len());
//     println!("First Price: {}", prices[0]);
//     println!("Last Price: {}", prices[prices.len() - 1]);

//     prices[2] = 12000;

//     let total_price: u32 = prices.iter().sum();
//     let average_price: f32 = total_price as f32 / prices.len() as f32;
//     println!("Updated prices: {:?}", prices);
//     println!("Total Price: {}", total_price);
//     println!("Average Price: {:.2}", average_price);
// }

// // exercise 6
// use std::mem::size_of;

// fn main() {
//     println!("Size of u8: {} bytes", size_of::<u8>());
//     println!("Size of i32: {} bytes", size_of::<i32>());
//     println!("Size of i64: {} bytes", size_of::<i64>());
//     println!("Size of u128: {} bytes", size_of::<u128>());
//     println!("Size of f32: {} bytes", size_of::<f32>());
//     println!("Size of f64: {} bytes", size_of::<f64>());
//     println!("Size of bool: {} bytes", size_of::<bool>());
//     println!("Size of char: {} bytes", size_of::<char>());
//     println!("Size of usize: {} bytes", size_of::<usize>());
//     println!("Size of [i32; 5]: {} bytes", size_of::<[i32; 5]>());
//     println!("Size of [u8; 10]: {} bytes", size_of::<[u8; 10]>());
//     println!("Size of (): {} bytes", size_of::<()>());
// }

// // exercise 7
// fn main() {
//     let age: u8 = 26;

//     let balance: u32 = 100_000;
//     let admin_fee: i32 = 2_500;

//     let final_balance: u32 = balance - admin_fee as u32;

//     let rating: f32 = 5.0;

//     let grade: char = 'A';
//     let is_active: bool = true;

//     let developer: (&str, u8, bool) = ("John Doe", 26, true);

//     let scores: [u32; 3] = [85, 90, 88];

//     println!("Age: {age}");
//     println!("Final balance: {final_balance}");
//     println!("Rating: {rating}");
//     println!("Grade: {grade}");
//     println!("Active: {is_active}");
//     println!("Developer: {developer:?}");
//     println!("First score: {}", scores[0]);
// }
fn main() {
    let result = -10 / 3;
    println!("{result}");
}
