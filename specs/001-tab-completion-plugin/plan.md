
# Implementation Plan: Tab Completion Plugin for ZSH

**Branch**: `001-tab-completion-plugin` | **Date**: 2025-09-30 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/Volumes/Work/completer/specs/001-tab-completion-plugin/spec.md`

## Execution Flow (/plan command scope)
```
1. Load feature spec from Input path
   → If not found: ERROR "No feature spec at {path}"
2. Fill Technical Context (scan for NEEDS CLARIFICATION)
   → Detect Project Type from file system structure or context (web=frontend+backend, mobile=app+api)
   → Set Structure Decision based on project type
3. Fill the Constitution Check section based on the content of the constitution document.
4. Evaluate Constitution Check section below
   → If violations exist: Document in Complexity Tracking
   → If no justification possible: ERROR "Simplify approach first"
   → Update Progress Tracking: Initial Constitution Check
5. Execute Phase 0 → research.md
   → If NEEDS CLARIFICATION remain: ERROR "Resolve unknowns"
6. Execute Phase 1 → contracts, data-model.md, quickstart.md, agent-specific template file (e.g., `CLAUDE.md` for Claude Code, `.github/copilot-instructions.md` for GitHub Copilot, `GEMINI.md` for Gemini CLI, `QWEN.md` for Qwen Code or `AGENTS.md` for opencode).
7. Re-evaluate Constitution Check section
   → If new violations: Refactor design, return to Phase 1
   → Update Progress Tracking: Post-Design Constitution Check
8. Plan Phase 2 → Describe task generation approach (DO NOT create tasks.md)
9. STOP - Ready for /tasks command
```

**IMPORTANT**: The /plan command STOPS at step 7. Phases 2-4 are executed by other commands:
- Phase 2: /tasks command creates tasks.md
- Phase 3-4: Implementation execution (manual or via tools)

## Summary
Intelligent ZSH tab completion plugin with case-insensitive matching, visual feedback, and complex cycling behavior. Uses Rust for core logic and state management with thin ZSH wrapper for terminal integration, enabling robust testing while maintaining seamless ZSH integration.

## Technical Context
**Language/Version**: Rust 1.75+ (core logic), ZSH 5.8+ (shell integration)
**Primary Dependencies**: clap (CLI), serde (serialization), termion/crossterm (terminal control)
**Storage**: N/A (stateless completion engine)
**Testing**: cargo test (unit), GitHub Actions (CI), property-based testing for edge cases
**Target Platform**: Unix-like systems (Linux, macOS) with ZSH
**Project Type**: single (Rust binary + ZSH plugin wrapper)
**Performance Goals**: <50ms completion response time, <10MB memory usage
**Constraints**: ZSH plugin compatibility (antigen, oh-my-zsh, nix), terminal color support
**Scale/Scope**: Single-user local completion, thousands of completion items, containerized testing

## Constitution Check
*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Safety-by-Design Check**:
- [x] All external inputs have explicit validation (ZSH command line parsing, file system access)
- [x] Error handling includes graceful degradation (fallback to default ZSH completion)
- [x] Performance optimizations are documented with safety trade-offs (caching vs. accuracy)
- [x] No assumptions about external data or systems (validate all file paths, commands)

**Test Coverage Check**:
- [x] Unit tests planned for all functions (Rust core logic, state management)
- [x] Integration tests cover system interactions (ZSH integration, terminal rendering)
- [x] Edge cases identified and test scenarios defined (quote handling, cursor positioning)
- [x] TDD approach planned where feasible (Rust components)

**Code Readability Check**:
- [x] Component names are clear and descriptive (CompletionEngine, SelectionState)
- [x] Complex logic will be documented (cycling behavior, quote preservation)
- [x] Consistent patterns chosen for the codebase (Result types, error handling)
- [x] Minimal cognitive load design principles applied (separation of concerns)

## Project Structure

### Documentation (this feature)
```
specs/[###-feature]/
├── plan.md              # This file (/plan command output)
├── research.md          # Phase 0 output (/plan command)
├── data-model.md        # Phase 1 output (/plan command)
├── quickstart.md        # Phase 1 output (/plan command)
├── contracts/           # Phase 1 output (/plan command)
└── tasks.md             # Phase 2 output (/tasks command - NOT created by /plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->
```
zsh-tab-completer/          # Rust project root
├── src/
│   ├── main.rs             # CLI entry point
│   ├── completion/
│   │   ├── mod.rs
│   │   ├── engine.rs       # Core completion logic
│   │   ├── matcher.rs      # Prefix matching algorithms
│   │   └── display.rs      # Terminal rendering
│   ├── state/
│   │   ├── mod.rs
│   │   ├── selection.rs    # Selection state management
│   │   └── cycling.rs      # Tab cycling behavior
│   └── zsh/
│       ├── mod.rs
│       ├── parser.rs       # Command line parsing
│       └── integration.rs  # ZSH API integration
├── tests/
│   ├── unit/               # Unit tests for Rust components
│   ├── integration/        # ZSH integration tests
│   └── property/           # Property-based edge case tests
├── plugin/
│   ├── zsh-tab-completer.plugin.zsh  # Main plugin file
│   ├── completions/        # ZSH completion functions
│   └── keybindings/        # Tab/Shift-Tab key bindings
├── docker/
│   └── Dockerfile          # Container for testing
└── .github/
    └── workflows/
        ├── test.yml        # CI testing
        └── release.yml     # Automated deployment
```

**Structure Decision**: Single Rust project with ZSH plugin wrapper. Rust handles core logic, state management, and testing while ZSH plugin provides seamless terminal integration and key bindings.

## Phase 0: Outline & Research
1. **Extract unknowns from Technical Context** above:
   - For each NEEDS CLARIFICATION → research task
   - For each dependency → best practices task
   - For each integration → patterns task

2. **Generate and dispatch research agents**:
   ```
   For each unknown in Technical Context:
     Task: "Research {unknown} for {feature context}"
   For each technology choice:
     Task: "Find best practices for {tech} in {domain}"
   ```

3. **Consolidate findings** in `research.md` using format:
   - Decision: [what was chosen]
   - Rationale: [why chosen]
   - Alternatives considered: [what else evaluated]

**Output**: research.md with all NEEDS CLARIFICATION resolved

## Phase 1: Design & Contracts
*Prerequisites: research.md complete*

1. **Extract entities from feature spec** → `data-model.md`:
   - Entity name, fields, relationships
   - Validation rules from requirements
   - State transitions if applicable

2. **Generate API contracts** from functional requirements:
   - For each user action → endpoint
   - Use standard REST/GraphQL patterns
   - Output OpenAPI/GraphQL schema to `/contracts/`

3. **Generate contract tests** from contracts:
   - One test file per endpoint
   - Assert request/response schemas
   - Tests must fail (no implementation yet)

4. **Extract test scenarios** from user stories:
   - Each story → integration test scenario
   - Quickstart test = story validation steps

5. **Update agent file incrementally** (O(1) operation):
   - Run `.specify/scripts/bash/update-agent-context.sh claude`
     **IMPORTANT**: Execute it exactly as specified above. Do not add or remove any arguments.
   - If exists: Add only NEW tech from current plan
   - Preserve manual additions between markers
   - Update recent changes (keep last 3)
   - Keep under 150 lines for token efficiency
   - Output to repository root

**Output**: data-model.md, /contracts/*, failing tests, quickstart.md, agent-specific file

## Phase 2: Task Planning Approach
*This section describes what the /tasks command will do - DO NOT execute during /plan*

**Task Generation Strategy**:
- Load `.specify/templates/tasks-template.md` as base
- Generate tasks from Phase 1 design docs (contracts, data model, quickstart)
- Each contract → contract test task [P]
- Each entity → model creation task [P]
- Each user story → integration test scenario
- Implementation tasks to make tests pass
- Container-based workflow tasks for CI/CD

**Ordering Strategy**:
- Setup: Project init, dependencies, container configuration
- TDD order: Tests before implementation
- Dependency order: Models before services before ZSH integration
- CI/CD: Container workflows, pre-commit hooks, automated deployment
- Mark [P] for parallel execution (independent files)

**Container Integration Tasks**:
- Setup macOS container development environment
- Create Dockerfile for testing and CI
- Implement pre-commit hooks in container
- Configure GitHub Actions with container workflows
- Setup automated deployment on tag push with version validation

**Estimated Output**: 35-40 numbered, ordered tasks in tasks.md

**IMPORTANT**: This phase is executed by the /tasks command, NOT by /plan

## Phase 3+: Future Implementation
*These phases are beyond the scope of the /plan command*

**Phase 3**: Task execution (/tasks command creates tasks.md)  
**Phase 4**: Implementation (execute tasks.md following constitutional principles)  
**Phase 5**: Validation (run tests, execute quickstart.md, performance validation)

## Complexity Tracking
*Fill ONLY if Constitution Check has violations that must be justified*

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |


## Progress Tracking
*This checklist is updated during execution flow*

**Phase Status**:
- [x] Phase 0: Research complete (/plan command)
- [x] Phase 1: Design complete (/plan command)
- [x] Phase 2: Task planning complete (/plan command - describe approach only)
- [ ] Phase 3: Tasks generated (/tasks command)
- [ ] Phase 4: Implementation complete
- [ ] Phase 5: Validation passed

**Gate Status**:
- [x] Initial Constitution Check: PASS
- [x] Post-Design Constitution Check: PASS
- [x] All NEEDS CLARIFICATION resolved
- [x] Complexity deviations documented

---
*Based on Constitution v1.0.0 - See `.specify/memory/constitution.md`*
