use euler_001::sum_multiples;

fn main() {
    // Calculate the sum of multiples of 3 or 5 below 1000
    let result = sum_multiples(1000);

    // Display problem identification and result
    println!("Project Euler Problem 1: Multiples of 3 or 5");
    println!("Sum of multiples of 3 or 5 below 1000: {}", result);
}
