---

description: "Task list for Project Euler Problem 1 implementation"
---

# Tasks: Project Euler Problem 1 - Multiples of 3 or 5

**Input**: Design documents from `/specs/001-problem-1-multiples/`
**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are REQUIRED per Constitution Principle III (Test-Driven Verification - NON-NEGOTIABLE)

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root (`problem-001/rust/`)
- Project structure: `problem-001/rust/src/`, `problem-001/rust/tests/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic Rust structure

- [X] T001 Create Cargo.toml in problem-001/rust/ with package metadata (name: "euler-001", version: "0.1.0", edition: "2021")
- [X] T002 [P] Create src/ directory in problem-001/rust/
- [X] T003 [P] Create tests/ directory in problem-001/rust/
- [X] T004 [P] Create initial .gitignore for Rust project (target/, Cargo.lock for binaries)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [X] T005 Create empty lib.rs in problem-001/rust/src/ with module-level documentation for Problem 1
- [X] T006 Create empty main.rs in problem-001/rust/src/ with basic structure
- [X] T007 Verify project builds successfully with `cargo build`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Calculate Sum of Multiples (Priority: P1) 🎯 MVP

**Goal**: Implement core calculation logic that computes the sum of multiples of 3 or 5 below a given limit

**Independent Test**: Can be fully tested by calling `sum_multiples(10)` and verifying result is 23, and `sum_multiples(1000)` produces the correct answer

### Tests for User Story 1 (TDD - Write FIRST) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [X] T008 [P] [US1] Create integration_test.rs in problem-001/rust/tests/ with test module structure
- [X] T009 [P] [US1] Write test_example_case_limit_10 in tests/integration_test.rs (expects sum_multiples(10) == 23)
- [X] T010 [P] [US1] Write test_edge_case_limit_0 in tests/integration_test.rs (expects sum_multiples(0) == 0)
- [X] T011 [P] [US1] Write test_edge_case_limit_1 in tests/integration_test.rs (expects sum_multiples(1) == 0)
- [X] T012 [P] [US1] Write test_edge_case_limit_15 in tests/integration_test.rs (expects sum_multiples(15) == 45)
- [X] T013 [P] [US1] Write test_boundary_limit_16 in tests/integration_test.rs (expects sum_multiples(16) == 60)
- [X] T014 [P] [US1] Write test_no_double_counting in tests/integration_test.rs (expects sum_multiples(31) == 225)
- [X] T015 [US1] Verify all tests FAIL with `cargo test` (red phase confirmed)

### Implementation for User Story 1

- [X] T016 [US1] Implement sum_multiples(limit: u32) -> u32 function signature in problem-001/rust/src/lib.rs
- [X] T017 [US1] Add documentation comments to sum_multiples explaining problem, parameters, returns, and examples
- [X] T018 [US1] Implement core algorithm using (1..limit).filter().sum() pattern in sum_multiples function
- [X] T019 [US1] Ensure filter predicate checks n % 3 == 0 || n % 5 == 0 (no double-counting)
- [X] T020 [US1] Mark sum_multiples as pub so it's accessible from tests and binary
- [X] T021 [US1] Run `cargo test` and verify all US1 tests pass (green phase)
- [X] T022 [US1] Write test_actual_problem_limit_1000 in tests/integration_test.rs with known correct answer
- [X] T023 [US1] Verify test_actual_problem_limit_1000 passes confirming correct solution

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently. Core calculation logic is complete and verified.

---

## Phase 4: User Story 2 - Display Clear Output (Priority: P2)

**Goal**: Implement user-friendly output formatting that displays problem number and calculated result

**Independent Test**: Can be verified by running `cargo run` and checking output includes "Problem 1" and formatted sum

### Implementation for User Story 2

- [X] T024 [US2] Import sum_multiples from lib module in problem-001/rust/src/main.rs
- [X] T025 [US2] Implement main() function that calls sum_multiples(1000) in problem-001/rust/src/main.rs
- [X] T026 [US2] Add println! statement displaying "Project Euler Problem 1: Multiples of 3 or 5" in main()
- [X] T027 [US2] Add println! statement displaying "Sum of multiples of 3 or 5 below 1000: {}" with result in main()
- [X] T028 [US2] Run `cargo run` and verify output format matches spec requirements
- [X] T029 [US2] Verify output includes problem identifier (acceptance scenario 1)
- [X] T030 [US2] Verify output shows sum in labeled format (acceptance scenario 2)
- [X] T031 [US2] Verify answer is easy to copy (acceptance scenario 3)

**Checkpoint**: At this point, User Stories 1 AND 2 are both complete and work independently. Full solution is functional.

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories and ensure quality standards

- [X] T032 [P] Run `cargo fmt` to format all code
- [X] T033 [P] Run `cargo clippy` and fix any warnings
- [X] T034 [P] Verify `cargo clippy -- -D warnings` passes with no warnings
- [X] T035 Add inline comments explaining the algorithm approach in lib.rs
- [X] T036 Add module-level documentation with problem link to projecteuler.net in lib.rs
- [X] T037 Verify Cargo.toml has proper metadata (authors, description, homepage link)
- [X] T038 [P] Run all tests with `cargo test` to ensure full suite passes
- [X] T039 Run release build with `cargo build --release` to verify optimized build
- [X] T040 Manual verification: Run `cargo run --release` and verify output is correct
- [X] T041 Verify solution completes in under 1 second (SC-003)
- [X] T042 Code review against constitution checklist (all 5 principles)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User Story 1 (Phase 3): Can start after Foundational - No dependencies on other stories
  - User Story 2 (Phase 4): Depends on User Story 1 completion (needs sum_multiples function)
- **Polish (Phase 5)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - Independently testable
- **User Story 2 (P2)**: Depends on User Story 1 (needs sum_multiples function to display output)

### Within Each User Story

- **User Story 1**: Tests before implementation (TDD)
  1. Write all tests (T008-T014) - can be done in parallel
  2. Verify tests fail (T015)
  3. Implement function (T016-T020) - sequential
  4. Verify tests pass (T021)
  5. Add final test (T022-T023)

- **User Story 2**: Implementation only (display logic)
  1. All tasks (T024-T031) are mostly sequential
  2. Verification tasks (T028-T031) can be done together

### Parallel Opportunities

- **Setup Phase**: All tasks marked [P] can run in parallel (T002, T003, T004)
- **User Story 1 Tests**: All test writing tasks (T008-T014) can run in parallel
- **Polish Phase**: Independent tasks marked [P] can run in parallel (T032, T033, T034, T038, T039)

---

## Parallel Example: User Story 1

```bash
# Launch all test writing tasks for User Story 1 together:
Task: "Write test_example_case_limit_10 in tests/integration_test.rs"
Task: "Write test_edge_case_limit_0 in tests/integration_test.rs"
Task: "Write test_edge_case_limit_1 in tests/integration_test.rs"
Task: "Write test_edge_case_limit_15 in tests/integration_test.rs"
Task: "Write test_boundary_limit_16 in tests/integration_test.rs"
Task: "Write test_no_double_counting in tests/integration_test.rs"

# After tests written, verify they fail (sequential checkpoint)
# Then implement algorithm (sequential tasks T016-T020)
# Finally verify tests pass (sequential checkpoint T021)
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently with `cargo test`
5. Verify correct answer for Problem 1
6. This is a minimal viable solution - can be submitted to Project Euler

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → **MVP Complete!**
3. Add User Story 2 → Test independently → Enhanced UX
4. Add Polish → Quality assurance → **Production Ready**
5. Each increment adds value without breaking previous functionality

### Full Implementation

1. Complete all phases sequentially (Phase 1 → 2 → 3 → 4 → 5)
2. Total: 42 tasks
3. Estimated time: 2-4 hours for complete, polished solution
4. Critical path: Setup → Foundational → US1 Tests → US1 Implementation → US2 → Polish

---

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- **TDD Required**: Tests MUST fail before implementing (Constitution Principle III)
- Commit after each logical group of tasks
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence

---

## Constitution Compliance Checklist

This task list ensures compliance with all constitution principles:

- ✅ **I. Problem-Focused Solutions**: T001 creates dedicated directory structure, T037 adds project metadata
- ✅ **II. Algorithmic Clarity**: T035-T036 add documentation, T018 uses clear iterator pattern
- ✅ **III. Test-Driven Verification**: T008-T015 (tests first), T021 (verify pass), T022-T023 (final validation)
- ✅ **IV. Language Idiomatic Best Practices**: T018 (iterators), T032-T034 (fmt, clippy)
- ✅ **V. Documentation and Attribution**: T007 (module docs), T036 (problem link), T037 (metadata)

---

## Success Criteria Validation

All spec success criteria (SC-001 through SC-006) are validated by tasks:

- **SC-001** (Example case = 23): T009 test_example_case_limit_10
- **SC-002** (Correct answer for 1000): T022 test_actual_problem_limit_1000
- **SC-003** (< 1 second): T041 manual timing verification
- **SC-004** (All tests pass): T038 full test suite
- **SC-005** (Edge cases handled): T010-T014 edge case tests
- **SC-006** (Clear output format): T028-T031 output verification
