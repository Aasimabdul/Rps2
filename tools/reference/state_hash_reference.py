#!/usr/bin/env python3
"""Independent reference for the deterministic accounting test vectors.

Re-implements, in Python, (a) the FNV-1a 64 hash, (b) the documented
architectural-state serialization used by `IopCpu::state_hash` and
`EeCpu::state_hash`, and (c) the semantics of the seven instructions in the
fixed test program. It does NOT model PS2 hardware: it checks that the Rust
implementation matches this documented format, not that the format matches a
real console.

Usage: python3 tools/reference/state_hash_reference.py
"""
import struct

MASK64 = 0xFFFFFFFFFFFFFFFF
FNV_OFFSET = 0xCBF29CE484222325
FNV_PRIME = 0x100000001B3

# Fixed test program (word address = index * 4). Branch at 0x10 is taken to
# 0x18 and the instruction at 0x14 is its delay slot.
PROGRAM = [
    0x24080005,  # 0x00 ADDIU $t0,$zero,5
    0x2409FFFD,  # 0x04 ADDIU $t1,$zero,-3
    0x01090018,  # 0x08 MULT  $t0,$t1
    0x00005012,  # 0x0c MFLO  $t2
    0x10000001,  # 0x10 BEQ   $zero,$zero,+1
    0x240B0007,  # 0x14 ADDIU $t3,$zero,7 (delay slot)
    0xAC0A0028,  # 0x18 SW    $t2,40($zero)
]
RAM_SIZE = 64


def fnv(data, h=FNV_OFFSET):
    for byte in data:
        h ^= byte
        h = (h * FNV_PRIME) & MASK64
    return h


def sext(value, bits, to):
    value &= (1 << bits) - 1
    if value & (1 << (bits - 1)):
        value -= 1 << bits
    return value & ((1 << to) - 1)


def run(width):
    """width 32 = IOP semantics, width 64 = EE semantics (32-bit word ops
    sign-extended into 64-bit registers)."""
    mask = (1 << width) - 1
    gpr = [0] * 32
    hi = lo = 0
    pc = 0
    pending = None
    ram = bytearray(RAM_SIZE)
    for index, word in enumerate(PROGRAM):
        ram[index * 4 : index * 4 + 4] = struct.pack("<I", word)
    trace = FNV_OFFSET
    executed = 0

    def state_hash():
        tag = b"IOPCPU1\0" if width == 32 else b"EECPU1\0\0"
        fmt = "<I" if width == 32 else "<Q"
        data = bytearray(tag)
        for value in gpr:
            data += struct.pack(fmt, value)
        data += struct.pack(fmt, hi) + struct.pack(fmt, lo)
        data += struct.pack("<I", pc)
        if pending is None:
            data += b"\x00" + struct.pack("<I", 0)
        else:
            data += b"\x01" + struct.pack("<I", pending)
        data += b"\x00" * (32 * 4)  # COP0 stays zero in this program
        if width == 64:
            data += b"\x00" * (32 * 8)  # FPRs stay zero
        return fnv(data)

    for _ in range(len(PROGRAM)):
        step_pc = pc
        word = struct.unpack("<I", ram[pc : pc + 4])[0]
        branch = pending
        pending = None
        pc = (pc + 4) & 0xFFFFFFFF
        op = word >> 26
        rs, rt, rd = (word >> 21) & 31, (word >> 16) & 31, (word >> 11) & 31
        imm = word & 0xFFFF
        if op == 0x09:  # ADDIU
            gpr[rt] = (gpr[rs] + sext(imm, 16, width)) & mask
        elif op == 0x00 and (word & 63) == 0x18:  # MULT
            a = sext(gpr[rs], 32, 64)
            b = sext(gpr[rt], 32, 64)
            a = a - (1 << 64) if a >> 63 else a
            b = b - (1 << 64) if b >> 63 else b
            product = (a * b) & MASK64
            lo = sext(product & 0xFFFFFFFF, 32, width)
            hi = sext(product >> 32, 32, width)
        elif op == 0x00 and (word & 63) == 0x12:  # MFLO
            gpr[rd] = lo
        elif op == 0x04:  # BEQ
            if gpr[rs] == gpr[rt]:
                pending = (step_pc + 4 + (sext(imm, 16, 32) << 2)) & 0xFFFFFFFF
        elif op == 0x2B:  # SW
            address = (gpr[rs] + sext(imm, 16, width)) & 0xFFFFFFFF
            ram[address : address + 4] = struct.pack("<I", gpr[rt] & 0xFFFFFFFF)
        else:
            raise SystemExit(f"unmodelled instruction {word:#010x}")
        if branch is not None:
            pc = branch
        gpr[0] = 0
        executed += 1
        trace = fnv(
            struct.pack("<I", step_pc) + struct.pack("<I", word) + struct.pack("<Q", state_hash()),
            trace,
        )

    return {
        "executed": executed,
        "pc": pc,
        "pending": pending,
        "t0": gpr[8],
        "t1": gpr[9],
        "t2": gpr[10],
        "t3": gpr[11],
        "hi": hi,
        "lo": lo,
        "ram_word_40": struct.unpack("<I", ram[40:44])[0],
        "state_hash": state_hash(),
        "ram_hash": fnv(bytes(ram)),
        "trace_digest": trace,
    }


if __name__ == "__main__":
    for name, width in (("IOP", 32), ("EE", 64)):
        result = run(width)
        print(f"[{name}]")
        for key, value in result.items():
            shown = "None" if value is None else (f"{value:#018x}" if "hash" in key or "digest" in key else f"{value:#x}")
            print(f"  {key:13} {shown}")
