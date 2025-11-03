# Project Euler Rust Solutions Constitution

<!--
SYNC IMPACT REPORT
==================
Version Change: Initial version → 1.0.0
Modified Principles: N/A (initial creation)
Added Sections:
  - Core Principles (5 principles)
  - Development Standards
  - Solution Quality Standards
  - Governance

Templates Status:
  ✅ plan-template.md - Reviewed, constitution check section compatible
  ✅ spec-template.md - Reviewed, requirements and testing approach aligned
  ✅ tasks-template.md - Reviewed, task categorization compatible
  ⚠️  commands/*.md - No command templates found (acceptable, not required)

Follow-up TODOs: None
-->

## Core Principles

### I. Problem-Focused Solutions

Each Project Euler problem MUST be solved as a standalone executable. Solutions MUST:
- Reside in dedicated problem-specific directories (e.g., `problem-001/`, `problem-002/`)
- Be independently buildable and runnable
- Include the problem number and description as documentation
- Output results to stdout in a clear, verifiable format

**Rationale**: Project Euler problems are independent challenges. Each solution should be self-contained to facilitate learning, comparison, and verification against known answers.

### II. Algorithmic Clarity Over Premature Optimization

Solutions MUST prioritize readability and algorithmic understanding first, performance second. Code MUST:
- Use descriptive variable and function names that reflect mathematical concepts
- Include comments explaining the algorithmic approach and mathematical reasoning
- Separate core algorithm logic from I/O operations
- Document time/space complexity where non-trivial

**Rationale**: The primary goal is learning and demonstrating problem-solving approaches. Optimized but opaque code defeats the educational purpose. Optimize only when correctness and clarity are established.

### III. Test-Driven Verification (NON-NEGOTIABLE)

Every solution MUST include automated tests that verify correctness. Testing MUST:
- Include the example case(s) provided in the problem description
- Test edge cases and boundary conditions where applicable
- Verify the final answer against the known correct result (when available)
- Follow Test-Driven Development: Write tests → Verify tests fail → Implement solution → Verify tests pass

**Rationale**: Project Euler problems have definitive correct answers. TDD ensures solutions are verifiable, prevents regressions, and builds confidence in correctness before submission.

### IV. Language Idiomatic Best Practices

All Rust solutions MUST follow Rust idioms and best practices. Code MUST:
- Use Rust's type system effectively (enums, pattern matching, Option/Result)
- Leverage iterators and functional patterns where appropriate
- Handle errors explicitly (no unwrap() in production paths without justification)
- Pass `cargo clippy` with no warnings
- Be formatted with `cargo fmt`

**Rationale**: Solutions serve as learning artifacts. They should demonstrate proper Rust usage, not just solve the problem. Future readers should learn correct patterns, not anti-patterns.

### V. Documentation and Attribution

Each solution MUST include clear documentation. Documentation MUST:
- State the problem number, title, and link to projecteuler.net
- Explain the mathematical approach or algorithm used
- Document any external resources or references consulted
- Include runtime/performance notes for solutions requiring optimization

**Rationale**: Solutions should be understandable months or years later. Proper attribution respects the Project Euler community and helps others learn from the approach.

## Development Standards

### Build and Execution Standards

- Each problem directory MUST contain a valid `Cargo.toml` with appropriate metadata
- Solutions MUST build cleanly with `cargo build --release`
- Solutions MUST execute with `cargo run` and print the answer clearly
- Solutions MUST complete execution in reasonable time (< 1 minute unless problem requires longer)

### Code Organization

- Algorithmic logic MUST be separated into library functions in `src/lib.rs` or modules
- Binary entry point (`src/main.rs`) MUST handle only I/O and invocation
- Helper functions and mathematical utilities SHOULD be in dedicated modules
- Tests MUST be in `tests/` directory or inline with `#[cfg(test)]` modules

### Version Control

- Each problem solution MUST be committed as a discrete unit
- Commit messages MUST reference the problem number (e.g., "Solved Problem 42: Triangular words")
- Do not commit solution answers to public repositories (Project Euler policy)

## Solution Quality Standards

### Correctness Criteria

Solutions are considered complete when:
1. All tests pass (`cargo test`)
2. The solution produces the correct answer for the problem
3. Code passes linting (`cargo clippy`)
4. Code is properly formatted (`cargo fmt`)
5. Documentation explains the approach

### Performance Expectations

- Solutions SHOULD complete in < 1 second for problems 1-100
- Solutions MAY take longer for advanced problems (100+) if algorithmic complexity requires it
- Optimization MUST NOT sacrifice correctness or clarity without documented justification
- Benchmark non-trivial solutions using `cargo bench` or timing output

## Governance

### Constitution Authority

This constitution supersedes ad-hoc coding practices. All solutions, documentation, and testing MUST comply with these principles. Violations require explicit justification and approval.

### Amendment Process

Amendments to this constitution require:
1. Documentation of the proposed change and rationale
2. Review of impact on existing solutions
3. Version increment following semantic versioning (see below)
4. Update of all dependent template files

### Versioning Policy

Constitution versions follow MAJOR.MINOR.PATCH:
- **MAJOR**: Backward-incompatible changes (e.g., removing a principle, requiring migration of existing solutions)
- **MINOR**: Additive changes (e.g., new principle, expanded guidance)
- **PATCH**: Clarifications, wording improvements, typo fixes

### Compliance Review

- All pull requests MUST verify compliance with constitution principles
- Complexity or principle violations MUST be documented in plan.md Complexity Tracking section
- Simplicity is preferred; additional abstraction MUST be justified

**Version**: 1.0.0 | **Ratified**: 2025-11-02 | **Last Amended**: 2025-11-02
