# Copilot Repository Instructions (`NomoLynx/clang`)

## 1. Mandatory Pre-PR Local Build & Full Test Suite Gate

Because cross-repo GitHub Actions E2E CI triggers **post-merge on `main`**, **every pull request prepared for review or merge must first run a local build and execute all current C and assembly test cases in QEMU** — never rely solely on targeted compiler unit tests or only newly added `.c` fixtures.

### Required 7-Repo Sibling Workspace
Build and validate in a clean 7-repository sibling layout (preserving any uncommitted work in active local checkouts):
- `clang`, `riscv_asm_lib`, `test_code_data`, `core_utils`, `parser_lib`, `rust_macro`, `rust_macro_internal`

### Required Pre-PR Verification Command
Run the full unified build + QEMU test runner (`-Mode all`) from the sibling `test_code_data` repository:

- **Windows (`pwsh` / PowerShell + WSL Ubuntu QEMU):**
  ```powershell
  pwsh -NoProfile -File ..\test_code_data\tooling\qemu_exe\run_qemu.ps1 -Mode all -WslDistro Ubuntu
  ```
- **Linux (`pwsh` + native QEMU):**
  ```bash
  pwsh -NoProfile -File ../test_code_data/tooling/qemu_exe/run_qemu.ps1 -Mode all
  ```

A PR is ready for review/merge only when `-Mode all` exits `0` with **`0` unexpected regressions** across:
1. `rust_unit_tests` (`clang`, `riscv_asm_lib`, `cbuild`, `nomobuild`)
2. `clang_c_tests` (all existing `test_code_data/clang/*.c` programs plus any new C regression cases)
3. `asm_unit_tests`, `asm_root_and_solutions`, and `asm_generated_tests`

## 2. C Compiler Engineering Guardrails

- **Native Pipeline & Acceptance Exit Codes**: C programs compile to RISC-V assembly through `languages::clang::build_clang`, assemble/link into native RISC-V ELFs via `riscv_asm_lib` (`cbuild`), and pass **only** on observed QEMU guest exit code **`42` or `142`**. Failure markers in tests must never use `42` or `142`.
- **Register & Frame Safety**: Never clobber live caller/callee-saved variable bindings during temporary expression/snippet lowering, and maintain 16-byte stack frame alignment across calls and nested scopes.
- **Clean Commits**: Never commit generated `.s` / `.elf` outputs, `clang_symbol_table.md`, `logs/`, or Cargo `target/` artifacts.

## 3. Pull Request Description Format

Every PR description must include:
1. **Summary & Issues Resolved**: Clear explanation of the C language/codegen issue, failure symptoms, and root causes being resolved.
2. **Key Changes (with Associated Changed Files)**: Numbered key changes listing the exact changed file paths in each heading (for example, `1. **Short Title (`src/languages/clang/file1.rs`, `src/languages/clang/file2.rs`)**`), plus an **Associated Changed Files** mapping table when multiple files are modified.
3. **Validation**: Exact local unit-test and full-suite (`run_qemu.ps1 -Mode all`) QEMU verification results (`Pass` / `Known Baseline` / `0` regressions).
