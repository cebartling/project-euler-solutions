# Quickstart: Project Euler Problem 1 - Multiples of 3 or 5

**Feature**: 001-problem-1-multiples
**Date**: 2025-11-02
**Problem Link**: https://projecteuler.net/problem=1

## Problem Description

**Project Euler Problem 1: Multiples of 3 or 5**

If we list all the natural numbers below 10 that are multiples of 3 or 5, we get 3, 5, 6, and 9. The sum of these multiples is 23.

**Task**: Find the sum of all the multiples of 3 or 5 below 1000.

**Example**: For numbers below 10, the answer is 23.

## Quick Start

### Prerequisites

- Rust 1.75 or later (install from https://rustup.rs/)
- Git (for cloning the repository)

### Build and Run

```bash
# Navigate to the project directory
cd problem-001/rust

# Build the project
cargo build --release

# Run the solution
cargo run --release

# Expected output:
# Project Euler Problem 1: Multiples of 3 or 5
# Sum of multiples of 3 or 5 below 1000: 233168
```

### Run Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_example_case_limit_10
```

### Lint and Format

```bash
# Check code formatting
cargo fmt --check

# Apply code formatting
cargo fmt

# Run linter (clippy)
cargo clippy

# Run clippy with all warnings
cargo clippy -- -D warnings
```

## Project Structure

```
problem-001/rust/
├── Cargo.toml                  # Rust project manifest
├── src/
│   ├── lib.rs                 # Core algorithm: sum_multiples()
│   └── main.rs                # Entry point: I/O and invocation
└── tests/
    └── integration_test.rs    # Integration tests for all scenarios
```

## Algorithm Explanation

### Approach

The solution uses an **iterative range-based algorithm** with Rust's functional iterator patterns:

1. **Generate Range**: Create an iterator over numbers from 1 to limit-1 (exclusive upper bound)
2. **Filter Multiples**: Keep only numbers that are multiples of 3 or 5
3. **Sum Results**: Reduce the filtered numbers to a single sum value

### Conceptual Code

```rust
pub fn sum_multiples(limit: u32) -> u32 {
    (1..limit)
        .filter(|n| n % 3 == 0 || n % 5 == 0)
        .sum()
}
```

### Key Points

- **No Double-Counting**: Numbers like 15, 30, 45 (multiples of both 3 and 5) are counted once due to logical OR
- **Exclusive Upper Bound**: `1..limit` means 1 through limit-1, so 1000 is NOT included when limit=1000
- **Lazy Evaluation**: Iterator is consumed once without intermediate allocations
- **Time Complexity**: O(n) where n is the limit - must check each number
- **Space Complexity**: O(1) - only accumulates the final sum

### Why This Approach?

**Clarity First** (Constitution Principle II):
- Direct translation of problem statement
- Easy to understand and verify
- Demonstrates Rust's functional programming features

**Alternatives Considered**:
1. Mathematical formula using inclusion-exclusion principle (faster but less clear)
2. Mutable accumulator with for-loop (less idiomatic Rust)
3. Recursive solution (unnecessary complexity)

For the problem size (limit=1000), the simple iterative approach is more than fast enough (< 1 microsecond).

## Test Cases

### Example Case (from problem)
```rust
assert_eq!(sum_multiples(10), 23);
// Multiples below 10: 3, 5, 6, 9
// Sum: 3 + 5 + 6 + 9 = 23
```

### Edge Cases
```rust
assert_eq!(sum_multiples(0), 0);   // No numbers below 0
assert_eq!(sum_multiples(1), 0);   // No numbers below 1
assert_eq!(sum_multiples(15), 45); // Boundary test
```

### Actual Problem
```rust
assert_eq!(sum_multiples(1000), ANSWER);
// Answer verified against Project Euler
```

## Expected Output

When you run `cargo run --release`, you should see:

```
Project Euler Problem 1: Multiples of 3 or 5
Sum of multiples of 3 or 5 below 1000: 233168
```

**Note**: The actual answer (233168 in this example) is the correct solution to Project Euler Problem 1. According to Project Euler policy, solutions should not be committed to public repositories, but you can verify the answer on projecteuler.net after solving.

## Performance

### Expected Performance
- **Limit 1000**: < 1 millisecond
- **Limit 100,000**: ~10-50 milliseconds
- **Limit 1,000,000**: ~100-500 milliseconds

### Benchmarking (Optional)

To measure actual performance:

```rust
// Add to main.rs or separate benchmark
use std::time::Instant;

let start = Instant::now();
let result = sum_multiples(1000);
let duration = start.elapsed();

println!("Result: {}", result);
println!("Time: {:?}", duration);
```

Or use cargo bench (requires nightly Rust and benchmark setup).

## Learning Objectives

This solution demonstrates:

1. **Rust Iterators**: Using `filter()` and `sum()` on ranges
2. **Functional Programming**: Declarative style over imperative loops
3. **Type Safety**: u32 ensures non-negative values
4. **Testing**: TDD approach with comprehensive test coverage
5. **Code Organization**: Separation of library logic and binary entry point
6. **Documentation**: Clear comments and attribution

## Next Steps

### Optimization Challenge (Optional)

Try implementing the **mathematical formula** approach for comparison:

```
Sum of multiples of n below limit = n * k * (k + 1) / 2
  where k = (limit - 1) / n

Sum = sum_of_multiples_3 + sum_of_multiples_5 - sum_of_multiples_15
```

This reduces time complexity to O(1) but is less obvious.

**Question**: Which approach is better for learning? Which is better for production?

### Related Problems

- **Problem 2**: Even Fibonacci numbers (similar iteration pattern)
- **Problem 5**: Smallest multiple (LCM concepts)
- **Problem 6**: Sum square difference (mathematical formulas)

## Troubleshooting

### Build Errors

**Error**: `cargo: command not found`
- **Solution**: Install Rust from https://rustup.rs/

**Error**: `error: linker 'cc' not found`
- **Solution**: Install C compiler (macOS: Xcode Command Line Tools, Linux: build-essential, Windows: MSVC)

### Test Failures

**Error**: `assertion failed: (left == right)`
- **Check**: Are you handling the exclusive upper bound correctly? (1000 should NOT be included)
- **Check**: Are you avoiding double-counting multiples of 15?
- **Debug**: Print intermediate values to see which numbers are being summed

### Wrong Answer

If your answer doesn't match Project Euler:
1. Verify example case works (limit=10 → 23)
2. Check boundary: is limit exclusive or inclusive?
3. Check for double-counting: are multiples of 15 counted once or twice?
4. Test edge cases: limit=0, limit=1, limit=15

## Constitution Compliance

This solution adheres to all Project Euler Rust Solutions Constitution principles:

- ✅ **I. Problem-Focused**: Standalone executable in dedicated directory
- ✅ **II. Clarity First**: Readable algorithm with clear names and comments
- ✅ **III. Test-Driven**: TDD with example cases and edge cases
- ✅ **IV. Rust Idioms**: Functional iterators, type safety, clippy-clean
- ✅ **V. Documentation**: Problem reference, algorithm explanation, attribution

## References

- **Problem Source**: https://projecteuler.net/problem=1
- **Rust Book**: https://doc.rust-lang.org/book/
- **Iterator Docs**: https://doc.rust-lang.org/std/iter/trait.Iterator.html
- **Project Euler**: https://projecteuler.net/

---

**Author**: Project Euler Solutions Repository
**License**: See repository LICENSE
**Last Updated**: 2025-11-02
