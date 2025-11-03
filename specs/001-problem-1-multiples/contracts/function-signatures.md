# Function Contracts: Project Euler Problem 1 - Multiples of 3 or 5

**Feature**: 001-problem-1-multiples
**Date**: 2025-11-02
**Language**: Rust
**Status**: Complete

## Overview

This document defines the public API contracts for the Project Euler Problem 1 solution. These contracts specify function signatures, behavior, preconditions, postconditions, and usage examples.

## Public Library API

### `sum_multiples`

**Purpose**: Calculate the sum of all natural numbers below a given limit that are multiples of 3 or 5.

**Signature**:
```rust
pub fn sum_multiples(limit: u32) -> u32
```

**Parameters**:
- `limit: u32` - The exclusive upper bound for the range of numbers to evaluate
  - Valid range: `0..=u32::MAX`
  - Typical usage: `1000` for Problem 1
  - Edge cases: `0`, `1` (both return `0`)

**Returns**:
- `u32` - The sum of all multiples of 3 or 5 below the limit
  - Minimum value: `0` (when limit ≤ 3)
  - For limit=10: `23`
  - For limit=1000: Known correct answer for Problem 1

**Behavior**:
- Evaluates all natural numbers `n` where `1 <= n < limit`
- Includes `n` in sum if `n % 3 == 0 || n % 5 == 0`
- Numbers that are multiples of both 3 and 5 (e.g., 15, 30, 45) are counted exactly once
- Upper bound is exclusive (e.g., if limit=1000, 1000 itself is NOT included)

**Preconditions**:
- None (all u32 values are valid inputs)

**Postconditions**:
- Result is always non-negative (guaranteed by return type u32)
- Result is deterministic (same limit always produces same sum)
- For limit ≤ 3, result is always 0
- For limit = 10, result is always 23
- For limit = 16, result is always 60

**Time Complexity**: O(n) where n = limit
**Space Complexity**: O(1) (constant space, lazy iteration)

**Examples**:

```rust
// Example case from problem description
assert_eq!(sum_multiples(10), 23);
// Multiples below 10: 3, 5, 6, 9
// Sum: 3 + 5 + 6 + 9 = 23

// Edge case: limit of 0
assert_eq!(sum_multiples(0), 0);
// No numbers below 0 to consider

// Edge case: limit of 1
assert_eq!(sum_multiples(1), 0);
// No natural numbers below 1 are multiples

// Edge case: limit of 4
assert_eq!(sum_multiples(4), 3);
// Multiples below 4: 3
// Sum: 3

// Boundary test: limit of 16
assert_eq!(sum_multiples(16), 60);
// Multiples below 16: 3, 5, 6, 9, 10, 12, 15
// Sum: 3 + 5 + 6 + 9 + 10 + 12 + 15 = 60

// Actual problem: limit of 1000
let answer = sum_multiples(1000);
// Answer matches known Project Euler solution
```

**Error Handling**:
- Function is infallible (cannot fail for valid u32 inputs)
- No need for `Result<T, E>` or `Option<T>`
- Type system prevents invalid inputs (e.g., negative values)

**Thread Safety**:
- Function is pure (no side effects)
- Safe to call from multiple threads concurrently
- No shared mutable state

**Usage Notes**:
- This is a pure function: output depends only on input, no side effects
- Suitable for testing, benchmarking, and reuse
- Can be called multiple times with same or different limits
- No setup or teardown required

---

## Helper Functions (May be Private or Public)

### `is_multiple_of_3_or_5`

**Purpose**: Determine if a number is a multiple of 3 or 5.

**Signature**:
```rust
fn is_multiple_of_3_or_5(n: u32) -> bool
```

**Status**: Implementation detail (likely private)
- May be inlined into `sum_multiples` for simplicity
- If made public, provides reusable predicate for filtering

**Parameters**:
- `n: u32` - The number to test

**Returns**:
- `bool` - `true` if n is divisible by 3 or 5, `false` otherwise

**Behavior**:
- Returns `true` if `n % 3 == 0`
- Returns `true` if `n % 5 == 0`
- Returns `false` otherwise

**Examples**:
```rust
assert_eq!(is_multiple_of_3_or_5(3), true);   // Multiple of 3
assert_eq!(is_multiple_of_3_or_5(5), true);   // Multiple of 5
assert_eq!(is_multiple_of_3_or_5(15), true);  // Multiple of both
assert_eq!(is_multiple_of_3_or_5(7), false);  // Not a multiple
assert_eq!(is_multiple_of_3_or_5(0), true);   // 0 is divisible by everything
```

**Note**: This function may be inlined directly into the filter predicate rather than defined separately, depending on implementation clarity preferences.

---

## Binary Entry Point

### `main`

**Purpose**: Entry point for the executable, invokes library function and displays result.

**Signature**:
```rust
fn main()
```

**Behavior**:
1. Call `sum_multiples(1000)` to solve Problem 1
2. Format and print result to stdout
3. Include problem identification in output
4. Exit with status code 0 (success)

**Output Format** (example):
```
Project Euler Problem 1: Multiples of 3 or 5
Sum of multiples of 3 or 5 below 1000: 233168
```

**Requirements** (from spec User Story 2):
- ✓ Clearly identify this as Problem 1
- ✓ Show calculated sum in labeled format
- ✓ Answer easy to copy for verification

**Error Handling**:
- No errors expected (sum_multiples is infallible)
- If output fails (e.g., stdout closed), panic is acceptable

**Usage**:
```bash
cargo run
# Output:
# Project Euler Problem 1: Multiples of 3 or 5
# Sum of multiples of 3 or 5 below 1000: 233168
```

---

## Testing Contracts

### Integration Tests

**Test File**: `tests/integration_test.rs`

**Required Test Cases** (from spec acceptance scenarios):

```rust
#[test]
fn test_example_case_limit_10() {
    assert_eq!(sum_multiples(10), 23);
}

#[test]
fn test_actual_problem_limit_1000() {
    // Known correct answer from Project Euler
    assert_eq!(sum_multiples(1000), KNOWN_CORRECT_ANSWER);
}

#[test]
fn test_edge_case_limit_0() {
    assert_eq!(sum_multiples(0), 0);
}

#[test]
fn test_edge_case_limit_1() {
    assert_eq!(sum_multiples(1), 0);
}

#[test]
fn test_edge_case_limit_15() {
    assert_eq!(sum_multiples(15), 45);
    // Multiples below 15: 3, 5, 6, 9, 10, 12
    // Sum: 3 + 5 + 6 + 9 + 10 + 12 = 45
}

#[test]
fn test_boundary_limit_16() {
    assert_eq!(sum_multiples(16), 60);
    // Includes 15 (below 16), but not 16 itself
}

#[test]
fn test_no_double_counting() {
    // Verify that multiples of both 3 and 5 are counted once
    // Below 31: includes 15 and 30 (both multiples of 3 and 5)
    let result = sum_multiples(31);
    // Multiples: 3,5,6,9,10,12,15,18,20,21,24,25,27,30
    // If 15 and 30 were counted twice, result would be different
    assert_eq!(result, 225);
}
```

**Test Requirements**:
- All tests must pass (`cargo test`)
- Tests must be written BEFORE implementation (TDD)
- Tests must fail initially (red phase)
- Implementation makes tests pass (green phase)

---

## API Stability Guarantees

**Version**: 1.0.0 (initial implementation)

**Stability Promise**:
- `sum_multiples(limit: u32) -> u32` signature is stable
- Behavior is deterministic and will not change
- Performance characteristics may improve but never regress significantly

**Breaking Changes** (would require major version bump):
- Changing function signature (e.g., adding error handling)
- Changing behavior (e.g., including upper bound)
- Changing return type

**Non-Breaking Changes** (minor/patch version):
- Performance optimizations (while maintaining O(n) or better)
- Additional helper functions
- Documentation improvements
- Internal refactoring

---

## Contract Validation

**How to verify contracts are met**:

1. **Type Contracts**: Enforced by Rust compiler
   - Signature must match exactly
   - u32 ensures non-negativity

2. **Behavioral Contracts**: Enforced by tests
   - Integration tests verify all examples
   - Edge cases covered explicitly
   - Known answers validated

3. **Performance Contracts**: Verified by benchmarks (optional)
   - `cargo bench` can measure actual performance
   - Should complete in < 1ms for limit=1000

4. **Documentation Contracts**: Verified by doc tests
   - Examples in doc comments are executable
   - `cargo test --doc` validates examples

---

## Summary

**Public API**: Single function `sum_multiples(limit: u32) -> u32`
**Behavior**: Pure, deterministic, infallible
**Complexity**: O(n) time, O(1) space
**Testing**: 7+ test cases covering examples, edge cases, boundaries
**Stability**: Stable signature, deterministic behavior
**Usage**: Simple, straightforward, no error handling required

This contract aligns with:
- Constitution Principle I (Problem-Focused Solutions)
- Constitution Principle II (Algorithmic Clarity)
- Constitution Principle III (Test-Driven Verification)
- Spec FR-001 through FR-008 (Functional Requirements)
- Spec SC-001 through SC-006 (Success Criteria)
