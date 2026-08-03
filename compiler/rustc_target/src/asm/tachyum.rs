use std::fmt;

use rustc_span::Symbol;

use super::{InlineAsmArch, InlineAsmType, ModifierInfo};

def_reg_class! {
    Tachyum TachyumInlineAsmRegClass {
        reg,
    }
}

impl TachyumInlineAsmRegClass {
    pub fn valid_modifiers(self, _arch: super::InlineAsmArch) -> &'static [char] {
        &[]
    }

    pub fn suggest_class(self, _arch: InlineAsmArch, _ty: InlineAsmType) -> Option<Self> {
        None
    }

    pub fn suggest_modifier(
        self,
        _arch: InlineAsmArch,
        _ty: InlineAsmType,
    ) -> Option<ModifierInfo> {
        None
    }

    pub fn default_modifier(self, _arch: InlineAsmArch) -> Option<ModifierInfo> {
        None
    }

    pub fn supported_types(
        self,
        _arch: InlineAsmArch,
    ) -> &'static [(InlineAsmType, Option<Symbol>)] {
        match self {
            Self::reg => types! { _: I8, I16, I32, I64; },
        }
    }
}

// Reserved registers come from `getReservedRegs` in the LLVM backend
// (llvm/lib/Target/Tachyum/TachyumRegisterInfo.cpp): R0/`sp`, R1/`tp`, R7/`fp`,
// R8 (base pointer), R15/`ra`. The general-purpose file is GPR64 = R0..R31
// (TachyumRegisterInfo.td).
//
// Only the integer `reg` class is supported in v1. Scalar floating-point in the
// vector register file (the backend's `'x'` constraint) is not exposed yet: the
// Tachyum AsmPrinter substitutes FP inline-asm operands using the integer
// width-view (`w`/`l`), which the FP instructions reject — that needs a backend
// fix before an `freg` class is usable. See GitLab llvm-project (inline-asm
// FP-view follow-up).
def_regs! {
    Tachyum TachyumInlineAsmReg TachyumInlineAsmRegClass {
        r2: reg = ["r2"],
        r3: reg = ["r3"],
        r4: reg = ["r4"],
        r5: reg = ["r5"],
        r6: reg = ["r6"],
        r9: reg = ["r9"],
        r10: reg = ["r10"],
        r11: reg = ["r11"],
        r12: reg = ["r12"],
        r13: reg = ["r13"],
        r14: reg = ["r14"],
        r16: reg = ["r16"],
        r17: reg = ["r17"],
        r18: reg = ["r18"],
        r19: reg = ["r19"],
        r20: reg = ["r20"],
        r21: reg = ["r21"],
        r22: reg = ["r22"],
        r23: reg = ["r23"],
        r24: reg = ["r24"],
        r25: reg = ["r25"],
        r26: reg = ["r26"],
        r27: reg = ["r27"],
        r28: reg = ["r28"],
        r29: reg = ["r29"],
        r30: reg = ["r30"],
        r31: reg = ["r31"],
        #error = ["r0", "sp"] =>
            "the stack pointer cannot be used as an operand for inline asm",
        #error = ["r1", "tp"] =>
            "the thread pointer cannot be used as an operand for inline asm",
        #error = ["r7", "fp"] =>
            "the frame pointer cannot be used as an operand for inline asm",
        #error = ["r8"] =>
            "the base pointer cannot be used as an operand for inline asm",
        #error = ["r15", "ra"] =>
            "the link register cannot be used as an operand for inline asm",
    }
}

impl TachyumInlineAsmReg {
    pub fn emit(
        self,
        out: &mut dyn fmt::Write,
        _arch: InlineAsmArch,
        _modifier: Option<char>,
    ) -> fmt::Result {
        out.write_str(self.name())
    }
}
