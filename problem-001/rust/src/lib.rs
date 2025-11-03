//! # Project Euler Problem 1: Multiples of 3 or 5
//!
//! If we list all the natural numbers below 10 that are multiples of 3 or 5,
//! we get 3, 5, 6, and 9. The sum of these multiples is 23.
//!
//! Find the sum of all the multiples of 3 or 5 below 1000.
//!
//! ## Problem Link
//! https://projecteuler.net/problem=1
//!
//! ## Approach
//! This solution uses an iterative range-based algorithm with Rust's functional
//! iterator patterns to filter and sum multiples.

/// Calculate the sum of all natural numbers below a given limit that are multiples of 3 or 5.
///
/// # Arguments
///
/// * `limit` - The exclusive upper bound for the range of numbers to evaluate.
///   Natural numbers from 1 to limit-1 are checked.
///
/// # Returns
///
/// The sum of all multiples of 3 or 5 below the limit. Returns 0 if limit <= 1.
///
/// # Examples
///
/// ```
/// use euler_001::sum_multiples;
///
/// // Example from problem description
/// assert_eq!(sum_multiples(10), 23);
///
/// // Edge cases
/// assert_eq!(sum_multiples(0), 0);
/// assert_eq!(sum_multiples(1), 0);
/// ```
///
/// # Algorithm
///
/// Uses Rust's iterator chains to:
/// 1. Generate range from 1 to limit (exclusive)
/// 2. Filter numbers that are multiples of 3 or 5
/// 3. Sum the filtered numbers
///
/// Numbers that are multiples of both 3 and 5 (like 15, 30, 45) are counted
/// only once due to the logical OR in the filter predicate.
///
/// Time complexity: O(n) where n is the limit
/// Space complexity: O(1) - lazy evaluation, no intermediate storage
pub fn sum_multiples(limit: u32) -> u32 {
    (1..limit).filter(|n| n % 3 == 0 || n % 5 == 0).sum()
}
