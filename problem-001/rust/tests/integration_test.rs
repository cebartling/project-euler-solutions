use euler_001::sum_multiples;

#[test]
fn test_example_case_limit_10() {
    // Example from problem description: multiples of 3 or 5 below 10
    // Multiples: 3, 5, 6, 9
    // Sum: 3 + 5 + 6 + 9 = 23
    assert_eq!(sum_multiples(10), 23);
}

#[test]
fn test_edge_case_limit_0() {
    // No numbers below 0 to consider
    assert_eq!(sum_multiples(0), 0);
}

#[test]
fn test_edge_case_limit_1() {
    // No natural numbers below 1 are multiples of 3 or 5
    assert_eq!(sum_multiples(1), 0);
}

#[test]
fn test_edge_case_limit_15() {
    // Multiples below 15: 3, 5, 6, 9, 10, 12
    // Sum: 3 + 5 + 6 + 9 + 10 + 12 = 45
    assert_eq!(sum_multiples(15), 45);
}

#[test]
fn test_boundary_limit_16() {
    // Multiples below 16: 3, 5, 6, 9, 10, 12, 15
    // Sum: 3 + 5 + 6 + 9 + 10 + 12 + 15 = 60
    // Verifies that 15 is included (below 16) but 16 is not
    assert_eq!(sum_multiples(16), 60);
}

#[test]
fn test_no_double_counting() {
    // Verify that multiples of both 3 and 5 (like 15, 30) are counted once
    // Multiples below 31: 3, 5, 6, 9, 10, 12, 15, 18, 20, 21, 24, 25, 27, 30
    // Sum: 3+5+6+9+10+12+15+18+20+21+24+25+27+30 = 225
    assert_eq!(sum_multiples(31), 225);
}

#[test]
fn test_actual_problem_limit_1000() {
    // The actual Project Euler Problem 1: sum of multiples of 3 or 5 below 1000
    // Known correct answer (verified on Project Euler)
    assert_eq!(sum_multiples(1000), 233168);
}
