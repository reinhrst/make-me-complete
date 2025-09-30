# Tasks: Tab Completion Plugin for ZSH

**Input**: Design documents from `/Volumes/Work/completer/specs/001-tab-completion-plugin/`
**Prerequisites**: plan.md (required), research.md, data-model.md, contracts/

## Format: `[ID] [P?] Description`
- **[P]**: Can run in parallel (different files, no dependencies)
- Include exact file paths in descriptions

## Path Conventions
- **Single project**: `src/`, `tests/` at repository root
- Paths shown below assume Rust project structure from plan.md

## Phase 3.1: Setup & Container Configuration
- [x] T001 Create Rust project structure with Cargo.toml and src/ directory structure
- [x] T002 Initialize Cargo.toml with clap, serde, termion/crossterm dependencies (Rust 1.75+)
- [x] T003 [P] Configure linting and formatting tools (clippy, rustfmt, pre-commit hooks)
- [x] T004 [P] Create Dockerfile for development and testing environment
- [x] T005 [P] Setup macOS container development workflow scripts
- [x] T006 [P] Configure GitHub Actions CI workflow with container support
- [x] T007 [P] Create ZSH plugin directory structure in plugin/

## Phase 3.2: Tests First (TDD) ⚠️ MUST COMPLETE BEFORE 3.3
**CRITICAL: These tests MUST be written and MUST FAIL before ANY implementation**
**SAFETY-BY-DESIGN: All tests must include input validation and error handling scenarios**

### Contract Tests [P]
- [x] T008 [P] Contract test /complete endpoint in tests/contract/test_complete_api.rs
- [x] T009 [P] Contract test /navigate endpoint in tests/contract/test_navigate_api.rs
- [x] T010 [P] Contract test /undo endpoint in tests/contract/test_undo_api.rs

### Integration Tests [P]
- [x] T011 [P] Integration test basic tab completion in tests/integration/test_basic_completion.rs
- [x] T012 [P] Integration test quote preservation in tests/integration/test_quote_handling.rs
- [x] T013 [P] Integration test cycling behavior in tests/integration/test_navigation.rs
- [x] T014 [P] Integration test oh-my-zsh plugin installation in tests/integration/test_ohmyzsh.sh
- [ ] T015 [P] Integration test antigen plugin installation in tests/integration/test_antigen.sh
- [ ] T016 [P] Integration test manual plugin installation in tests/integration/test_manual.sh

### Property-Based Tests [P]
- [x] T017 [P] Property test quote handling edge cases in tests/property/test_quote_preservation.rs
- [ ] T018 [P] Property test cursor positioning edge cases in tests/property/test_cursor_behavior.rs

## Phase 3.3: Core Implementation (ONLY after tests are failing)

### Data Models [P]
- [x] T019 [P] CompletionItem model in src/completion/models/completion_item.rs
- [x] T020 [P] CompletionGroup model in src/completion/models/completion_group.rs
- [x] T021 [P] SelectionState model in src/state/selection_state.rs
- [x] T022 [P] QuoteContext model in src/zsh/quote_context.rs
- [x] T023 [P] CompletionRequest model in src/completion/models/request.rs
- [x] T024 [P] CompletionResponse model in src/completion/models/response.rs

### Core Services
- [x] T025 CompletionEngine service in src/completion/engine.rs
- [x] T026 PrefixMatcher service in src/completion/matcher.rs
- [x] T027 DisplayRenderer service in src/completion/display.rs
- [x] T028 CyclingManager service in src/state/cycling.rs

### CLI Implementation
- [x] T029 Main CLI binary in src/main.rs
- [x] T030 Complete subcommand handler in src/cli/complete.rs
- [x] T031 Navigate subcommand handler in src/cli/navigate.rs
- [x] T032 Undo subcommand handler in src/cli/undo.rs

### ZSH Integration
- [x] T033 Command line parser in src/zsh/parser.rs
- [x] T034 ZSH API integration in src/zsh/integration.rs
- [x] T035 Main ZSH plugin file in plugin/zsh-tab-completer.plugin.zsh
- [x] T036 ZSH completion function in plugin/completions/_zsh-tab-completer
- [x] T037 Key bindings setup in plugin/keybindings/tab-bindings.zsh

## Phase 3.4: Integration & Error Handling
- [ ] T038 Input validation and sanitization across all entry points
- [ ] T039 Error handling with graceful fallback to default ZSH completion
- [ ] T040 Performance monitoring and response time tracking
- [ ] T041 Logging and debugging infrastructure
- [ ] T042 Session state management and caching

## Phase 3.5: Container Workflows & CI/CD
- [ ] T043 [P] Pre-commit hooks in .pre-commit-config.yaml with container execution
- [ ] T044 [P] GitHub Actions test workflow following literate-math patterns
- [ ] T045 [P] GitHub Actions release workflow with version validation
- [ ] T046 [P] Automated deployment on tag push with version consistency checks
- [ ] T047 [P] Container-based performance benchmarking

## Phase 3.6: Polish & Documentation
- [ ] T048 [P] Unit tests for validation logic in tests/unit/test_validation.rs
- [ ] T049 [P] Performance tests ensuring <50ms response time in tests/performance/
- [ ] T050 [P] Update README.md with installation and usage instructions
- [ ] T051 [P] Create CHANGELOG.md with version history
- [ ] T052 [P] Generate API documentation with cargo doc
- [ ] T053 Run comprehensive integration testing across all plugin managers
- [ ] T054 Manual testing following quickstart.md scenarios

## Dependencies
**Critical Path**:
- Setup (T001-T007) before everything
- Tests (T008-T018) before implementation (T019-T042)
- Models (T019-T024) before services (T025-T028)
- Services before CLI (T029-T032)
- CLI before ZSH integration (T033-T037)
- Core implementation before integration (T038-T042)
- Implementation before CI/CD (T043-T047)
- Everything before polish (T048-T054)

**Parallel Groups**:
- T003-T007: Setup tasks (different files)
- T008-T010: Contract tests (different endpoints)
- T011-T018: Integration and property tests (different scenarios)
- T019-T024: Data model implementation (different files)
- T043-T047: CI/CD workflows (different files)
- T048-T052: Documentation tasks (different files)

## Parallel Example
```bash
# Launch contract tests together (T008-T010):
Task: "Contract test /complete endpoint in tests/contract/test_complete_api.rs"
Task: "Contract test /navigate endpoint in tests/contract/test_navigate_api.rs"
Task: "Contract test /undo endpoint in tests/contract/test_undo_api.rs"

# Launch data model implementation together (T019-T024):
Task: "CompletionItem model in src/completion/models/completion_item.rs"
Task: "CompletionGroup model in src/completion/models/completion_group.rs"
Task: "SelectionState model in src/state/selection_state.rs"
Task: "QuoteContext model in src/zsh/quote_context.rs"
Task: "CompletionRequest model in src/completion/models/request.rs"
Task: "CompletionResponse model in src/completion/models/response.rs"

# Launch CI/CD workflows together (T043-T047):
Task: "Pre-commit hooks in .pre-commit-config.yaml with container execution"
Task: "GitHub Actions test workflow following literate-math patterns"
Task: "GitHub Actions release workflow with version validation"
Task: "Automated deployment on tag push with version consistency checks"
Task: "Container-based performance benchmarking"
```

## Container Integration Notes
- All tests run within containers using macOS `container` command
- Pre-commit hooks execute linting, testing, and validation in isolated environment
- CI/CD workflows follow literate-math repository patterns with version validation
- Container-based benchmarking ensures consistent performance measurement
- Automated deployment triggered only after all container-based validations pass

## Notes
- [P] tasks = different files, no dependencies between them
- Verify tests fail before implementing (TDD requirement)
- All ZSH integration must preserve quote styles per FR-002
- Performance requirement: <50ms response time per FR-043
- Container workflows ensure consistent testing environment
- Version validation prevents inconsistent releases

## Validation Checklist
*GATE: Checked before marking tasks complete*

- [ ] All API endpoints have corresponding contract tests
- [ ] All data model entities have implementation tasks
- [ ] All tests come before implementation (TDD compliance)
- [ ] Parallel tasks truly independent (different files)
- [ ] Each task specifies exact file path
- [ ] No task modifies same file as another [P] task
- [ ] Container workflows integrated throughout development process
- [ ] Pre-commit hooks prevent broken commits
- [ ] Automated deployment only after comprehensive validation