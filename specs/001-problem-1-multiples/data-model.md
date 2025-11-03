# Data Model: Project Euler Problem 1 - Multiples of 3 or 5

**Feature**: 001-problem-1-multiples
**Date**: 2025-11-02
**Status**: Complete

## Overview

This document defines the data entities and types for the Project Euler Problem 1 solution. Since this is a computational problem without persistence, the "data model" consists primarily of function signatures, input/output types, and the conceptual entities from the problem domain.

## Core Entities

### Natural Number

**Concept**: A positive integer (1, 2, 3, ...) that is evaluated to determine if it's a multiple of 3 or 5.

**Representation**: `u32`
- Type: Unsigned 32-bit integer
- Range: 0 to 4,294,967,295
- Justification: Natural numbers are non-negative, problem limit (1000) fits comfortably

**Constraints**:
- Must be positive for problem purposes (1 ≤ n < limit)
- Zero is a valid boundary case (returns 0)

**Validation Rules**:
- No explicit validation needed for u32 type
- Rust's type system ensures non-negative values
- Limit parameter defines upper bound (exclusive)

### Limit

**Concept**: The exclusive upper bound for the range of natural numbers to evaluate.

**Representation**: `u32`
- Type: Unsigned 32-bit integer
- Default: 1000 (for Problem 1)
- Range: 0 to 4,294,967,295

**Constraints**:
- Must be non-negative (enforced by type)
- Represents exclusive upper bound (numbers BELOW this limit)

**Validation Rules**:
- Limit of 0 or 1: Valid, returns 0 (no numbers to consider)
- Large limits: May impact performance but no hard limit enforced

**Behavior**:
- `limit=10`: Evaluates 1, 2, 3, 4, 5, 6, 7, 8, 9 (not 10)
- `limit=1000`: Evaluates 1, 2, 3, ..., 998, 999 (not 1000)

### Multiple

**Concept**: A natural number that is divisible by 3 or 5 with no remainder.

**Representation**: Implicit (boolean predicate)
- Not stored explicitly, computed on-the-fly
- Predicate: `n % 3 == 0 || n % 5 == 0`

**Rules**:
- **Multiple of 3**: n % 3 == 0 (e.g., 3, 6, 9, 12, ...)
- **Multiple of 5**: n % 5 == 0 (e.g., 5, 10, 15, 20, ...)
- **Multiple of both**: Counted once (e.g., 15, 30, 45, ...)
  - Logical OR ensures no double-counting
  - 15 satisfies `15 % 3 == 0` (already included, short-circuit)

**Examples**:
- 3: ✓ Multiple of 3
- 5: ✓ Multiple of 5
- 6: ✓ Multiple of 3
- 7: ✗ Not a multiple of 3 or 5
- 15: ✓ Multiple of both (counted once)

### Sum

**Concept**: The accumulated total of all natural numbers that are multiples of 3 or 5 below the limit.

**Representation**: `u32`
- Type: Unsigned 32-bit integer
- Accumulates during iteration
- Final result returned to caller

**Constraints**:
- Must be non-negative (sum of positive numbers)
- For limit=1000, sum is well within u32 range
- Maximum possible sum (for realistic limits) < 2^32

**Calculation**:
- Initial value: 0
- Update rule: sum = sum + n (for each n where is_multiple_of_3_or_5(n))
- Final value: Returned to caller

**Examples**:
- limit=10: Sum = 3 + 5 + 6 + 9 = 23
- limit=1: Sum = 0 (no numbers below 1)
- limit=1000: Sum = [known correct answer]

## Type Definitions

### Primary Types

```rust
// Input type: The exclusive upper bound for evaluation
type Limit = u32;

// Output type: The sum of multiples
type Sum = u32;

// Internal type: A natural number being evaluated
type NaturalNumber = u32;
```

### Justification for u32

**Why unsigned**:
- Natural numbers are positive (by mathematical definition)
- Limit is exclusive upper bound (non-negative)
- Sum of positive numbers is positive

**Why 32-bit**:
- Limit of 1000 << 2^32
- Sum for limit=1000 is approximately 233,168 << 2^32
- Even for larger limits (e.g., 100,000), sum fits in u32
- u32 is the idiomatic choice for non-large integer values in Rust

**Overflow Considerations**:
- For limit=1000: No overflow possible
- For limit=100,000: Sum ≈ 2,333,316,668 (still < 2^32 = 4,294,967,295)
- For limit > 200,000: May need u64 (out of scope for Problem 1)

## Data Flow

### Input → Processing → Output

```
Input: limit (u32)
  ↓
Range: 1..limit
  ↓
Filter: is_multiple_of_3_or_5(n)
  ↓
Reduce: sum(filtered_numbers)
  ↓
Output: sum (u32)
```

### Detailed Flow

1. **Input**: Receive `limit: u32` (e.g., 1000)
2. **Generate Range**: Create iterator over `1..limit` (exclusive upper bound)
3. **Filter Multiples**: Keep only numbers where `n % 3 == 0 || n % 5 == 0`
4. **Sum Accumulation**: Reduce filtered numbers to single sum value
5. **Output**: Return `sum: u32` to caller

### State Transitions

Since this is a pure computational function with no mutable state, there are no state transitions to model. The function is:
- **Stateless**: No persistent state between invocations
- **Pure**: Same input always produces same output
- **Referentially Transparent**: Can be replaced with its result value

## Validation Rules

### Input Validation

**Limit Parameter**:
- ✓ Type system enforces: `limit >= 0` (u32 is unsigned)
- ✓ Edge cases handled:
  - limit=0: Returns 0 (no numbers to evaluate)
  - limit=1: Returns 0 (no numbers below 1 are multiples)
  - limit=2: Returns 0 (1 is not a multiple of 3 or 5)
  - limit=3: Returns 0 (range is 1..3, only 1 and 2, neither are multiples)
  - limit=4: Returns 3 (range is 1..4, includes 3)

**No Invalid Inputs**:
- Rust's type system prevents negative values
- No need for Result<T, E> error handling for valid u32 inputs
- Function can be infallible: `fn sum_multiples(limit: u32) -> u32`

### Output Validation

**Sum Value**:
- ✓ Always non-negative (sum of non-negative numbers)
- ✓ Always deterministic (same limit → same sum)
- ✓ Always within u32 range for problem limits

### Invariants

**Mathematical Invariants**:
1. Sum is always >= 0
2. Sum for limit=L >= Sum for limit=L-1 (monotonically non-decreasing)
3. Sum for limit <= 3 is always 0
4. Sum for limit=10 is always 23 (example case)

**Implementation Invariants**:
1. No number is counted twice (OR logic prevents double-counting)
2. Upper bound is exclusive (1000 not included in sum for limit=1000)
3. Function is pure (no side effects, same input → same output)

## Examples with Data

### Example 1: limit=10

```
Input: limit = 10
Range: [1, 2, 3, 4, 5, 6, 7, 8, 9]

Evaluation:
  1: 1 % 3 = 1, 1 % 5 = 1 → Not a multiple → Skip
  2: 2 % 3 = 2, 2 % 5 = 2 → Not a multiple → Skip
  3: 3 % 3 = 0 → Multiple of 3 → Include (sum = 3)
  4: 4 % 3 = 1, 4 % 5 = 4 → Not a multiple → Skip
  5: 5 % 5 = 0 → Multiple of 5 → Include (sum = 8)
  6: 6 % 3 = 0 → Multiple of 3 → Include (sum = 14)
  7: 7 % 3 = 1, 7 % 5 = 2 → Not a multiple → Skip
  8: 8 % 3 = 2, 8 % 5 = 3 → Not a multiple → Skip
  9: 9 % 3 = 0 → Multiple of 3 → Include (sum = 23)

Output: sum = 23
```

### Example 2: limit=1 (Edge Case)

```
Input: limit = 1
Range: [] (empty, no numbers below 1)

Evaluation: No numbers to evaluate

Output: sum = 0
```

### Example 3: limit=16 (Boundary Test)

```
Input: limit = 16
Range: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]

Multiples: 3, 5, 6, 9, 10, 12, 15
Sum: 3 + 5 + 6 + 9 + 10 + 12 + 15 = 60

Output: sum = 60
```

Note: 15 is included (below 16), but if limit were 15, it would be excluded (below 15 means 1..15 exclusive).

## Relationships

Since this is a single computational function, there are no complex entity relationships. However, we can document the conceptual relationships:

```
Limit (1..N)
  │
  ├─> Natural Number (1)
  ├─> Natural Number (2)
  ├─> Natural Number (3) ──> is_multiple_of_3_or_5? ──> YES ──> Add to Sum
  ├─> Natural Number (4)
  ├─> Natural Number (5) ──> is_multiple_of_3_or_5? ──> YES ──> Add to Sum
  ├─> Natural Number (6) ──> is_multiple_of_3_or_5? ──> YES ──> Add to Sum
  └─> ...

Sum ──> Final Result
```

## Summary

**Core Types**: `u32` for all numeric values (Limit, NaturalNumber, Sum)
**Validation**: Type system enforces non-negativity, edge cases handled gracefully
**Invariants**: Pure function, deterministic, monotonic, no double-counting
**Relationships**: Linear data flow from input → filter → sum → output
**State**: Stateless, no persistence required

This data model is intentionally simple, reflecting the straightforward nature of the problem. Complexity is in the algorithm (documented in research.md), not in the data structures.
