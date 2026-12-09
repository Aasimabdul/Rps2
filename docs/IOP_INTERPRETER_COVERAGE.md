# IOP R3000A Interpreter Coverage Matrix

**Status:** partial interpreter coverage; not Phase 1 acceptance evidence by itself.  
**Source of truth:** `crates/cpu-iop/src/lib.rs` and tests under `crates/cpu-iop/tests/`.

This matrix describes the current implementation. “Implemented” means an opcode path exists; it does **not** imply complete hardware accuracy or test-ROM validation.

## Implemented opcode families

| Family | Current coverage | Regression coverage |
|---|---|---|
| Fixed/variable shifts | SLL, SLLV, SRL, SRLV, SRA, SRAV | `instruction_families.rs` |
| HI/LO transfers and arithmetic | MFHI, MFLO, MTHI, MTLO, MULT, MULTU, DIV, DIVU | `instruction_families.rs` |
| Register ALU | ADDU, SUBU, AND, OR, XOR, NOR, SLT, SLTU | `instruction_families.rs` |
| Jumps and branches | J, JAL, JR, JALR, BEQ, BNE, BLTZ/BGEZ and link variant, BLEZ, BGTZ | `instruction_families.rs` |
| Immediate ALU | ADDIU, SLTI, SLTIU, ANDI, ORI, XORI, LUI | `instruction_families.rs` |
| Loads/stores | LB, LBU, LH, LHU, LW, LWL, LWR, SB, SH, SW, SWL, SWR | `instruction_families.rs` |
| COP0 moves | MFC0, MTC0 | `exception_regressions.rs` covers Status-register transfers; other registers/privilege behavior need validation |
| Exceptions | SYSCALL, BREAK, reserved-instruction path; general/BEV vectors, EPC/Cause/BD, Status-stack push, and RFE restore | `exception_regressions.rs` |

## Known gaps — do not mark Phase 1 complete

- No published exhaustive opcode-by-opcode R3000A conformance suite.
- COP0 status/interrupt/privilege semantics still need broader validation; these regressions do not establish full R3000A conformance, and interrupt delivery is not integrated end-to-end.
- Address-error exceptions for every misaligned load/store path and precise exception state need more tests.
- Delay-slot exception coverage is focused, not exhaustive across all exception classes and branch forms.
- No identified, hashed legal IOP test ROM/homebrew run or repeatable boot trace is currently recorded here.
- Instruction/cycle accounting and deterministic trace/register/RAM-hash comparison against a reference are not yet established.
- MMIO, timer/interrupt integration, and DMA data movement remain separate system-bus acceptance gaps.

## Required next evidence

1. Add tests for every supported opcode and exception edge case, with explicit unsupported/reserved behavior.
2. Run a legally obtained test image and record its name, SHA-256, expected result, actual result, and command.
3. Record deterministic instruction counts and PC/register/RAM hashes across repeated runs.
4. Update this matrix only when tests or reference evidence support the change.

Do not use a proprietary BIOS or game image in the repository. User-supplied legally obtained images may be tested locally; record hashes and results without redistributing the image.
