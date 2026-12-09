# IOP R3000A Interpreter Coverage Matrix

**Status:** partial R3000A interpreter; not Phase 1 acceptance evidence by itself.  
**Source of truth:** `crates/cpu-iop/src/lib.rs` and tests under `crates/cpu-iop/tests/`.

“Implemented” means an opcode path exists. It does **not** imply complete hardware accuracy, privileged-mode enforcement, interrupt integration, or test-ROM conformance.

## Implemented instruction families

| Family | Implemented instructions / behavior | Regression evidence |
|---|---|---|
| Fixed shifts | SLL, SRL, SRA | `instruction_families.rs` |
| Variable shifts | SLLV, SRLV, SRAV | `instruction_families.rs` |
| HI/LO transfers | MFHI, MTHI, MFLO, MTLO | `instruction_families.rs` |
| Multiply/divide | MULT, MULTU, DIV, DIVU; divide-by-zero and signed MIN/-1 handling | `instruction_families.rs`, unit tests in `lib.rs` |
| Register ALU | ADD, ADDU, SUB, SUBU, AND, OR, XOR, NOR, SLT, SLTU | `instruction_families.rs`; overflow tests in `exception_regressions.rs` |
| Jumps/branches | J, JAL, JR, JALR, BEQ, BNE, BLTZ, BGEZ, BLTZAL, BGEZAL, BLEZ, BGTZ | `instruction_families.rs` |
| Immediate ALU | ADDI, ADDIU, SLTI, SLTIU, ANDI, ORI, XORI, LUI | `instruction_families.rs`; ADDI overflow tests in `exception_regressions.rs` |
| Loads | LB, LBU, LH, LHU, LW, LWL, LWR | `instruction_families.rs`; alignment regressions in `exception_regressions.rs` |
| Stores | SB, SH, SW, SWL, SWR | `instruction_families.rs`; alignment regressions in `exception_regressions.rs` |
| COP0 | MFC0, MTC0, RFE | `exception_regressions.rs` |
| COP1/COP2/COP3 opcodes (0x11–0x13) | Coprocessor Unusable exception with Cause.CE set to 1/2/3 | `exception_regressions.rs`, including delay-slot BD/EPC |
| Exceptions | Address error (load/fetch and store), syscall, breakpoint, reserved instruction, signed overflow; general/BEV vectors; EPC, Cause.ExcCode/BD; Status mode-stack push and RFE restore | `exception_regressions.rs` |

## Exception behavior currently covered

Exception codes below are the R3000A Cause.ExcCode values exercised by the current tests:

| ExcCode | Name | Existing coverage |
|---:|---|---|
| 4 | Address Error (load or instruction fetch) | Misaligned LH/LHU/LW and instruction fetch; delay-slot LW; BEV vector selection |
| 5 | Address Error (store) | Misaligned SH/SW; delay-slot SW and memory-preservation check |
| 8 | Syscall | General vector, EPC/Cause, and delay-slot BD/EPC |
| 9 | Breakpoint | Cause code and non-delay-slot BD clearing |
| 10 | Reserved Instruction | Unknown SPECIAL/opcode path and invalid COP0 operation |
| 11 | Coprocessor Unusable | Opcodes 0x11–0x13 with Cause.CE, and in a delay slot |
| 12 | Overflow | ADDI/ADD/SUB overflow and delay-slot ADDI |

Exception entry currently records EPC as the faulting instruction PC, or the branch PC when the fault occurs in a delay slot; sets Cause.BD for delay-slot faults; clears pending branch state; selects the BEV boot vector when Status.BEV is set; and pushes the low Status mode/interrupt stack bits. This is an implementation summary, not a claim of complete architectural conformance.

## Known gaps — do not mark Phase 1 complete

- No exhaustive opcode-by-opcode R3000A conformance suite or external reference comparison.
- COP0 register semantics, privilege restrictions, interrupt masks/pending bits, and interrupt delivery are not validated end-to-end.
- TLB/refill and other platform-specific exceptions are not implemented/validated as a complete system.
- Address-error coverage is representative, not exhaustive across all load/store opcodes, branch forms, and bus faults.
- Delay-slot exception coverage is focused, not exhaustive across all exception classes and branch forms.
- Coprocessor load/store opcodes (LWCz/SWCz) are not specifically handled or validated; Coprocessor Unusable behavior is covered only for opcodes 0x11–0x13.
- No identified, hashed legal IOP test ROM/homebrew run or repeatable boot trace is recorded here.
- Instruction/cycle accounting and deterministic trace/register/RAM-hash comparison against a reference are not established.
- MMIO, timer/interrupt integration, and DMA data movement remain separate system-bus acceptance gaps.

## Required next evidence

1. Add a regression for each implemented opcode and exception edge case; explicitly test unsupported/reserved behavior.
2. Run a legally obtained test image and record its name, SHA-256, expected result, actual result, and command.
3. Record deterministic instruction counts and PC/register/RAM hashes across repeated runs.
4. Update this matrix only when tests or reference evidence support the change.

Do not commit proprietary BIOS or game images. A legally obtained user-supplied image may be tested locally; record its hash and results without redistributing the image.
