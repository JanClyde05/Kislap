//! The processor: a 32-bit RISC-V core with multiply and divide, atomics, single-precision
//! floating point and the short instructions (RV32IMAFC, with the control registers). It is
//! the instruction set of the ESP32-C3, C6 and H2, with the floating point the ESP32-S3 has
//! in its own way.
//!
//! Every instruction is taken apart once, the first time it is run, and kept: a program is
//! in the read-only part of the memory, so what was taken apart stays true.

/// Where the program and what it never changes are: the flash, as the chip maps it. It is
/// as long as the program.
pub const ROM_BASE: u32 = 0x4200_0000;
/// The most flash a program may fill.
pub const ROM_SIZE: u32 = 4 << 20;
/// Where everything it changes is: the stack at the bottom, then its data, then the heap.
pub const RAM_BASE: u32 = 0x3FC0_0000;
pub const RAM_SIZE: u32 = 4 << 20;

/// Why the processor stopped running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// It ran as many instructions as it was given.
    Budget,
    /// It asks the machine for something: the number of the call is in `a7`.
    Call,
    /// It came back from an interrupt, or changed whether interrupts may come.
    Interrupts,
    /// It waits for an interrupt.
    Wait,
    Trap(Trap),
}

/// What a real chip would report as a panic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trap {
    IllegalInstruction(u32),
    InstructionAccess(u32),
    LoadAccess(u32),
    StoreAccess(u32),
    Breakpoint,
    /// Not a fault: a store that was held back while the machine tries a turn of the
    /// sketch's loop ahead of its time. See `Memory::guard`.
    Guarded,
}

impl Trap {
    /// As the chip's own panic handler names it.
    pub fn name(self) -> &'static str {
        match self {
            Trap::IllegalInstruction(_) => "Illegal instruction",
            Trap::InstructionAccess(_) => "Instruction access fault",
            Trap::LoadAccess(_) => "Load access fault",
            Trap::StoreAccess(_) => "Store access fault",
            Trap::Breakpoint => "Breakpoint",
            Trap::Guarded => "Guarded store",
        }
    }

    /// The address or the instruction it was about.
    pub fn value(self) -> u32 {
        match self {
            Trap::IllegalInstruction(value) | Trap::InstructionAccess(value) | Trap::LoadAccess(value) | Trap::StoreAccess(value) => value,
            Trap::Breakpoint | Trap::Guarded => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Op {
    Undecoded = 0,
    Illegal,
    Lui,
    Auipc,
    Jal,
    Jalr,
    Beq,
    Bne,
    Blt,
    Bge,
    Bltu,
    Bgeu,
    Lb,
    Lh,
    Lw,
    Lbu,
    Lhu,
    Sb,
    Sh,
    Sw,
    Addi,
    Slti,
    Sltiu,
    Xori,
    Ori,
    Andi,
    Slli,
    Srli,
    Srai,
    Add,
    Sub,
    Sll,
    Slt,
    Sltu,
    Xor,
    Srl,
    Sra,
    Or,
    And,
    Mul,
    Mulh,
    Mulhsu,
    Mulhu,
    Div,
    Divu,
    Rem,
    Remu,
    Nop,
    Ecall,
    Ebreak,
    Mret,
    Wfi,
    Csrrw,
    Csrrs,
    Csrrc,
    Csrrwi,
    Csrrsi,
    Csrrci,
    LrW,
    ScW,
    AmoSwap,
    AmoAdd,
    AmoXor,
    AmoAnd,
    AmoOr,
    AmoMin,
    AmoMax,
    AmoMinu,
    AmoMaxu,
    Flw,
    Fsw,
    Fmadd,
    Fmsub,
    Fnmsub,
    Fnmadd,
    Fadd,
    Fsub,
    Fmul,
    Fdiv,
    Fsqrt,
    Fsgnj,
    Fsgnjn,
    Fsgnjx,
    Fmin,
    Fmax,
    FcvtWS,
    FcvtWuS,
    FmvXW,
    Feq,
    Flt,
    Fle,
    Fclass,
    FcvtSW,
    FcvtSWu,
    FmvWX,
}

/// An instruction taken apart. `extra` is the third source of a fused multiply, or how a
/// conversion rounds.
#[derive(Clone, Copy, Debug)]
struct Insn {
    op: Op,
    rd: u8,
    rs1: u8,
    rs2: u8,
    extra: u8,
    len: u8,
    imm: i32,
}

const UNDECODED: Insn = Insn {
    op: Op::Undecoded,
    rd: 0,
    rs1: 0,
    rs2: 0,
    extra: 0,
    len: 4,
    imm: 0,
};

fn insn(op: Op, rd: u32, rs1: u32, rs2: u32, imm: i32, len: u8) -> Insn {
    Insn {
        op,
        rd: rd as u8,
        rs1: rs1 as u8,
        rs2: rs2 as u8,
        extra: 0,
        len,
        imm,
    }
}

fn illegal(len: u8) -> Insn {
    insn(Op::Illegal, 0, 0, 0, 0, len)
}

/// Six bits with their sign, as the short instructions carry a small number.
fn sext6(c: u32) -> i32 {
    ((((c >> 7) & 0x20) | ((c >> 2) & 0x1f)) as i32) << 26 >> 26
}

fn decode_short(c: u32) -> Insn {
    let quadrant = c & 3;
    let funct3 = (c >> 13) & 7;
    let low_rd = 8 + ((c >> 2) & 7);
    let low_rs1 = 8 + ((c >> 7) & 7);
    let rd = (c >> 7) & 31;
    let rs2 = (c >> 2) & 31;
    let word_offset = (((c >> 7) & 0x38) | ((c >> 4) & 0x4) | ((c << 1) & 0x40)) as i32;
    let jump = {
        let bits = ((c >> 1) & 0x800) | ((c << 2) & 0x400) | ((c >> 1) & 0x300) | ((c << 1) & 0x80) | ((c >> 1) & 0x40) | ((c << 3) & 0x20) | ((c >> 7) & 0x10) | ((c >> 2) & 0xe);
        (bits as i32) << 20 >> 20
    };
    let branch = {
        let bits = ((c >> 4) & 0x100) | ((c >> 7) & 0x18) | ((c << 1) & 0xc0) | ((c >> 2) & 0x6) | ((c << 3) & 0x20);
        (bits as i32) << 23 >> 23
    };
    match (quadrant, funct3) {
        (0, 0) => {
            let imm = ((c >> 7) & 0x30) | ((c >> 1) & 0x3c0) | ((c >> 4) & 0x4) | ((c >> 2) & 0x8);
            if imm == 0 {
                illegal(2)
            } else {
                insn(Op::Addi, low_rd, 2, 0, imm as i32, 2)
            }
        }
        (0, 2) => insn(Op::Lw, low_rd, low_rs1, 0, word_offset, 2),
        (0, 3) => insn(Op::Flw, low_rd, low_rs1, 0, word_offset, 2),
        (0, 6) => insn(Op::Sw, 0, low_rs1, low_rd, word_offset, 2),
        (0, 7) => insn(Op::Fsw, 0, low_rs1, low_rd, word_offset, 2),
        (1, 0) => insn(Op::Addi, rd, rd, 0, sext6(c), 2),
        (1, 1) => insn(Op::Jal, 1, 0, 0, jump, 2),
        (1, 2) => insn(Op::Addi, rd, 0, 0, sext6(c), 2),
        (1, 3) => {
            if rd == 2 {
                let bits = ((c >> 3) & 0x200) | ((c >> 2) & 0x10) | ((c << 1) & 0x40) | ((c << 4) & 0x180) | ((c << 3) & 0x20);
                let imm = (bits as i32) << 22 >> 22;
                if imm == 0 {
                    illegal(2)
                } else {
                    insn(Op::Addi, 2, 2, 0, imm, 2)
                }
            } else {
                let imm = sext6(c) << 12;
                if imm == 0 {
                    illegal(2)
                } else {
                    insn(Op::Lui, rd, 0, 0, imm, 2)
                }
            }
        }
        (1, 4) => {
            let shift = (((c >> 7) & 0x20) | ((c >> 2) & 0x1f)) as i32;
            match (c >> 10) & 3 {
                0 if shift < 32 => insn(Op::Srli, low_rs1, low_rs1, 0, shift, 2),
                1 if shift < 32 => insn(Op::Srai, low_rs1, low_rs1, 0, shift, 2),
                2 => insn(Op::Andi, low_rs1, low_rs1, 0, sext6(c), 2),
                3 if c & 0x1000 == 0 => {
                    let op = match (c >> 5) & 3 {
                        0 => Op::Sub,
                        1 => Op::Xor,
                        2 => Op::Or,
                        _ => Op::And,
                    };
                    insn(op, low_rs1, low_rs1, low_rd, 0, 2)
                }
                _ => illegal(2),
            }
        }
        (1, 5) => insn(Op::Jal, 0, 0, 0, jump, 2),
        (1, 6) => insn(Op::Beq, 0, low_rs1, 0, branch, 2),
        (1, 7) => insn(Op::Bne, 0, low_rs1, 0, branch, 2),
        (2, 0) => {
            let shift = (((c >> 7) & 0x20) | ((c >> 2) & 0x1f)) as i32;
            if shift < 32 {
                insn(Op::Slli, rd, rd, 0, shift, 2)
            } else {
                illegal(2)
            }
        }
        (2, 2) | (2, 3) => {
            let imm = (((c >> 7) & 0x20) | ((c >> 2) & 0x1c) | ((c << 4) & 0xc0)) as i32;
            if funct3 == 2 {
                if rd == 0 {
                    illegal(2)
                } else {
                    insn(Op::Lw, rd, 2, 0, imm, 2)
                }
            } else {
                insn(Op::Flw, rd, 2, 0, imm, 2)
            }
        }
        (2, 4) => {
            let high = c & 0x1000 != 0;
            match (high, rd, rs2) {
                (false, 0, 0) => illegal(2),
                (false, _, 0) => insn(Op::Jalr, 0, rd, 0, 0, 2),
                (false, _, _) => insn(Op::Add, rd, 0, rs2, 0, 2),
                (true, 0, 0) => insn(Op::Ebreak, 0, 0, 0, 0, 2),
                (true, _, 0) => insn(Op::Jalr, 1, rd, 0, 0, 2),
                (true, _, _) => insn(Op::Add, rd, rd, rs2, 0, 2),
            }
        }
        (2, 6) | (2, 7) => {
            let imm = (((c >> 7) & 0x3c) | ((c >> 1) & 0xc0)) as i32;
            insn(if funct3 == 6 { Op::Sw } else { Op::Fsw }, 0, 2, rs2, imm, 2)
        }
        _ => illegal(2),
    }
}

fn decode_long(raw: u32) -> Insn {
    let opcode = raw & 0x7f;
    let rd = (raw >> 7) & 31;
    let funct3 = (raw >> 12) & 7;
    let rs1 = (raw >> 15) & 31;
    let rs2 = (raw >> 20) & 31;
    let funct7 = raw >> 25;
    let imm_i = (raw as i32) >> 20;
    let imm_s = (((raw & 0xfe00_0000) as i32) >> 20) | ((raw >> 7) & 0x1f) as i32;
    let imm_b = (((raw & 0x8000_0000) as i32) >> 19) | ((raw & 0x80) << 4) as i32 | ((raw >> 20) & 0x7e0) as i32 | ((raw >> 7) & 0x1e) as i32;
    let imm_u = (raw & 0xffff_f000) as i32;
    let imm_j = (((raw & 0x8000_0000) as i32) >> 11) | (raw & 0xff000) as i32 | ((raw >> 9) & 0x800) as i32 | ((raw >> 20) & 0x7fe) as i32;
    let plain = |op: Op, imm: i32| insn(op, rd, rs1, rs2, imm, 4);
    match opcode {
        0x37 => plain(Op::Lui, imm_u),
        0x17 => plain(Op::Auipc, imm_u),
        0x6f => plain(Op::Jal, imm_j),
        0x67 if funct3 == 0 => plain(Op::Jalr, imm_i),
        0x63 => match funct3 {
            0 => plain(Op::Beq, imm_b),
            1 => plain(Op::Bne, imm_b),
            4 => plain(Op::Blt, imm_b),
            5 => plain(Op::Bge, imm_b),
            6 => plain(Op::Bltu, imm_b),
            7 => plain(Op::Bgeu, imm_b),
            _ => illegal(4),
        },
        0x03 => match funct3 {
            0 => plain(Op::Lb, imm_i),
            1 => plain(Op::Lh, imm_i),
            2 => plain(Op::Lw, imm_i),
            4 => plain(Op::Lbu, imm_i),
            5 => plain(Op::Lhu, imm_i),
            _ => illegal(4),
        },
        0x23 => match funct3 {
            0 => plain(Op::Sb, imm_s),
            1 => plain(Op::Sh, imm_s),
            2 => plain(Op::Sw, imm_s),
            _ => illegal(4),
        },
        0x13 => match funct3 {
            0 => plain(Op::Addi, imm_i),
            2 => plain(Op::Slti, imm_i),
            3 => plain(Op::Sltiu, imm_i),
            4 => plain(Op::Xori, imm_i),
            6 => plain(Op::Ori, imm_i),
            7 => plain(Op::Andi, imm_i),
            1 if funct7 == 0 => plain(Op::Slli, rs2 as i32),
            5 if funct7 == 0 => plain(Op::Srli, rs2 as i32),
            5 if funct7 == 0x20 => plain(Op::Srai, rs2 as i32),
            _ => illegal(4),
        },
        0x33 => {
            let op = match (funct7, funct3) {
                (0, 0) => Op::Add,
                (0, 1) => Op::Sll,
                (0, 2) => Op::Slt,
                (0, 3) => Op::Sltu,
                (0, 4) => Op::Xor,
                (0, 5) => Op::Srl,
                (0, 6) => Op::Or,
                (0, 7) => Op::And,
                (0x20, 0) => Op::Sub,
                (0x20, 5) => Op::Sra,
                (1, 0) => Op::Mul,
                (1, 1) => Op::Mulh,
                (1, 2) => Op::Mulhsu,
                (1, 3) => Op::Mulhu,
                (1, 4) => Op::Div,
                (1, 5) => Op::Divu,
                (1, 6) => Op::Rem,
                (1, 7) => Op::Remu,
                _ => Op::Illegal,
            };
            plain(op, 0)
        }
        0x0f => plain(Op::Nop, 0),
        0x73 => match funct3 {
            0 => match raw >> 20 {
                0 => plain(Op::Ecall, 0),
                1 => plain(Op::Ebreak, 0),
                0x302 => plain(Op::Mret, 0),
                0x105 => plain(Op::Wfi, 0),
                _ => illegal(4),
            },
            1 => plain(Op::Csrrw, (raw >> 20) as i32),
            2 => plain(Op::Csrrs, (raw >> 20) as i32),
            3 => plain(Op::Csrrc, (raw >> 20) as i32),
            5 => plain(Op::Csrrwi, (raw >> 20) as i32),
            6 => plain(Op::Csrrsi, (raw >> 20) as i32),
            7 => plain(Op::Csrrci, (raw >> 20) as i32),
            _ => illegal(4),
        },
        0x2f if funct3 == 2 => {
            let op = match raw >> 27 {
                0x02 => Op::LrW,
                0x03 => Op::ScW,
                0x01 => Op::AmoSwap,
                0x00 => Op::AmoAdd,
                0x04 => Op::AmoXor,
                0x0c => Op::AmoAnd,
                0x08 => Op::AmoOr,
                0x10 => Op::AmoMin,
                0x14 => Op::AmoMax,
                0x18 => Op::AmoMinu,
                0x1c => Op::AmoMaxu,
                _ => Op::Illegal,
            };
            plain(op, 0)
        }
        0x07 if funct3 == 2 => plain(Op::Flw, imm_i),
        0x27 if funct3 == 2 => plain(Op::Fsw, imm_s),
        0x43 | 0x47 | 0x4b | 0x4f if (raw >> 25) & 3 == 0 => {
            let op = match opcode {
                0x43 => Op::Fmadd,
                0x47 => Op::Fmsub,
                0x4b => Op::Fnmsub,
                _ => Op::Fnmadd,
            };
            let mut taken = plain(op, 0);
            taken.extra = (raw >> 27) as u8;
            taken
        }
        0x53 => {
            let op = match (funct7, funct3, rs2) {
                (0x00, _, _) => Op::Fadd,
                (0x04, _, _) => Op::Fsub,
                (0x08, _, _) => Op::Fmul,
                (0x0c, _, _) => Op::Fdiv,
                (0x2c, _, 0) => Op::Fsqrt,
                (0x10, 0, _) => Op::Fsgnj,
                (0x10, 1, _) => Op::Fsgnjn,
                (0x10, 2, _) => Op::Fsgnjx,
                (0x14, 0, _) => Op::Fmin,
                (0x14, 1, _) => Op::Fmax,
                (0x60, _, 0) => Op::FcvtWS,
                (0x60, _, 1) => Op::FcvtWuS,
                (0x70, 0, 0) => Op::FmvXW,
                (0x70, 1, 0) => Op::Fclass,
                (0x50, 2, _) => Op::Feq,
                (0x50, 1, _) => Op::Flt,
                (0x50, 0, _) => Op::Fle,
                (0x68, _, 0) => Op::FcvtSW,
                (0x68, _, 1) => Op::FcvtSWu,
                (0x78, 0, 0) => Op::FmvWX,
                _ => Op::Illegal,
            };
            let mut taken = plain(op, 0);
            taken.extra = funct3 as u8;
            taken
        }
        _ => illegal(4),
    }
}

/// The memory: the flash, which a program only reads, and the memory it works in.
pub struct Memory {
    pub rom: Vec<u8>,
    pub ram: Vec<u8>,
    /// Where in the working memory what lasts begins: below it is the stack of the sketch,
    /// which holds nothing once a function has come back.
    pub lasting: usize,
    /// Whether anything that lasts has been stored since this was last cleared.
    pub wrote: bool,
    /// While set, a store into what lasts is not made: the processor stops there instead.
    pub guard: bool,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            rom: Vec::new(),
            ram: vec![0; RAM_SIZE as usize],
            lasting: 0,
            wrote: false,
            guard: false,
        }
    }

    /// The bytes from an address on, for as many as are asked: of either part.
    pub fn slice(&self, address: u32, len: usize) -> Option<&[u8]> {
        let ram = address.wrapping_sub(RAM_BASE) as usize;
        if ram < RAM_SIZE as usize {
            return self.ram.get(ram..ram.checked_add(len)?);
        }
        let rom = address.wrapping_sub(ROM_BASE) as usize;
        self.rom.get(rom..rom.checked_add(len)?)
    }

    /// The bytes of the working memory from an address on, to write into.
    pub fn slice_mut(&mut self, address: u32, len: usize) -> Option<&mut [u8]> {
        let ram = address.wrapping_sub(RAM_BASE) as usize;
        self.ram.get_mut(ram..ram.checked_add(len)?)
    }

    /// A text that ends with a zero, as C has them. At most `most` bytes of it.
    pub fn text(&self, address: u32, most: usize) -> String {
        let mut bytes = Vec::new();
        for offset in 0..most {
            match self.slice(address.wrapping_add(offset as u32), 1) {
                Some(&[0]) | None => break,
                Some(byte) => bytes.push(byte[0]),
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[inline(always)]
    fn load<const N: usize>(&self, address: u32) -> Result<[u8; N], Trap> {
        let ram = address.wrapping_sub(RAM_BASE) as usize;
        if ram <= RAM_SIZE as usize - N {
            let mut out = [0u8; N];
            out.copy_from_slice(&self.ram[ram..ram + N]);
            return Ok(out);
        }
        let rom = address.wrapping_sub(ROM_BASE) as usize;
        if let Some(found) = self.rom.get(rom..rom.wrapping_add(N)) {
            let mut out = [0u8; N];
            out.copy_from_slice(found);
            return Ok(out);
        }
        Err(Trap::LoadAccess(address))
    }

    #[inline(always)]
    fn store<const N: usize>(&mut self, address: u32, bytes: [u8; N]) -> Result<(), Trap> {
        let ram = address.wrapping_sub(RAM_BASE) as usize;
        if ram <= RAM_SIZE as usize - N {
            if ram >= self.lasting {
                if self.guard {
                    return Err(Trap::Guarded);
                }
                self.wrote = true;
            }
            self.ram[ram..ram + N].copy_from_slice(&bytes);
            return Ok(());
        }
        Err(Trap::StoreAccess(address))
    }

    pub fn read_u32(&self, address: u32) -> Option<u32> {
        self.load::<4>(address).ok().map(u32::from_le_bytes)
    }

    pub fn write_u32(&mut self, address: u32, value: u32) -> bool {
        self.store(address, value.to_le_bytes()).is_ok()
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

/// The bit of `mstatus` that lets interrupts come, and the one that remembers it while an
/// interrupt is served.
const MIE: u32 = 1 << 3;
const MPIE: u32 = 1 << 7;

/// Everything a thread of the program has of its own: its registers and where it is.
#[derive(Clone, Debug)]
pub struct Context {
    pub x: [u32; 32],
    pub f: [u32; 32],
    pub pc: u32,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            x: [0; 32],
            f: [0; 32],
            pc: ROM_BASE,
        }
    }
}

pub struct Cpu {
    pub x: [u32; 32],
    /// The floating-point registers, as the bits they hold.
    pub f: [u32; 32],
    pub pc: u32,
    pub mstatus: u32,
    pub mtvec: u32,
    pub mepc: u32,
    pub mcause: u32,
    pub mtval: u32,
    pub mscratch: u32,
    pub mie: u32,
    pub fcsr: u32,
    /// Instructions run since it was made.
    pub count: u64,
    reservation: Option<u32>,
    code: Vec<Insn>,
}

/// A NaN as RISC-V makes them.
const NAN: u32 = 0x7fc0_0000;

#[inline(always)]
fn float(bits: u32) -> f32 {
    f32::from_bits(bits)
}

#[inline(always)]
fn bits(value: f32) -> u32 {
    if value.is_nan() {
        NAN
    } else {
        value.to_bits()
    }
}

/// A float as a whole number, rounded as `mode` says: to the nearest even, toward zero,
/// down, up, or to the nearest with halves away from zero.
fn rounded(value: f32, mode: u8) -> f64 {
    let value = f64::from(value);
    match mode {
        1 => value.trunc(),
        2 => value.floor(),
        3 => value.ceil(),
        4 => value.round(),
        _ => value.round_ties_even(),
    }
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            x: [0; 32],
            f: [0; 32],
            pc: ROM_BASE,
            mstatus: 0,
            mtvec: 0,
            mepc: 0,
            mcause: 0,
            mtval: 0,
            mscratch: 0,
            mie: 0,
            fcsr: 0,
            count: 0,
            reservation: None,
            code: Vec::new(),
        }
    }

    /// Makes room for a program of so many bytes, and forgets what it took apart of the
    /// one before.
    pub fn program(&mut self, bytes: usize) {
        self.code.clear();
        self.code.resize(bytes / 2, UNDECODED);
    }

    /// As it is when the chip is switched on.
    pub fn reset(&mut self, entry: u32) {
        self.x = [0; 32];
        self.f = [0; 32];
        self.pc = entry;
        self.mstatus = 0;
        self.mie = 0;
        self.fcsr = 0;
        self.reservation = None;
    }

    pub fn interrupts_enabled(&self) -> bool {
        self.mstatus & MIE != 0
    }

    /// Takes an interrupt: where it was is kept, and it goes to the handler the program set.
    pub fn interrupt(&mut self, cause: u32) {
        self.mepc = self.pc;
        self.mcause = 0x8000_0000 | cause;
        self.mstatus = (self.mstatus & !(MIE | MPIE)) | if self.mstatus & MIE != 0 { MPIE } else { 0 };
        self.pc = self.mtvec & !3;
        self.reservation = None;
    }

    /// The registers and the place as they are now.
    pub fn context(&self) -> Context {
        Context {
            x: self.x,
            f: self.f,
            pc: self.pc,
        }
    }

    /// Puts the registers and the place back as they were.
    pub fn restore(&mut self, context: &Context) {
        self.x = context.x;
        self.f = context.f;
        self.pc = context.pc;
        self.reservation = None;
    }

    /// What a thread has of its own, taken out so that another can be put in.
    pub fn swap(&mut self, context: &mut Context) {
        std::mem::swap(&mut self.x, &mut context.x);
        std::mem::swap(&mut self.f, &mut context.f);
        std::mem::swap(&mut self.pc, &mut context.pc);
        self.reservation = None;
    }

    fn csr_read(&self, number: u32) -> u32 {
        match number {
            0x001 => self.fcsr & 0x1f,
            0x002 => (self.fcsr >> 5) & 7,
            0x003 => self.fcsr & 0xff,
            0x300 => self.mstatus,
            // RV32 with I, M, A, F and C.
            0x301 => 0x4000_0000 | 1 << 8 | 1 << 12 | 1 | 1 << 5 | 1 << 2,
            0x304 => self.mie,
            0x305 => self.mtvec,
            0x340 => self.mscratch,
            0x341 => self.mepc,
            0x342 => self.mcause,
            0x343 => self.mtval,
            0xB00 | 0xC00 | 0xB02 | 0xC02 => self.count as u32,
            0xB80 | 0xC80 | 0xB82 | 0xC82 => (self.count >> 32) as u32,
            _ => 0,
        }
    }

    fn csr_write(&mut self, number: u32, value: u32) {
        match number {
            0x001 => self.fcsr = (self.fcsr & !0x1f) | (value & 0x1f),
            0x002 => self.fcsr = (self.fcsr & !0xe0) | ((value & 7) << 5),
            0x003 => self.fcsr = value & 0xff,
            0x300 => self.mstatus = value,
            0x304 => self.mie = value,
            0x305 => self.mtvec = value,
            0x340 => self.mscratch = value,
            0x341 => self.mepc = value & !1,
            0x342 => self.mcause = value,
            0x343 => self.mtval = value,
            _ => {}
        }
    }

    /// Runs up to `budget` instructions. Returns how many it ran and why it stopped. After
    /// `Stop::Call` the program counter is past the call: the machine answers in `a0` and
    /// `a1`, or sets the counter back to have the call made again.
    pub fn run(&mut self, memory: &mut Memory, budget: u64) -> (u64, Stop) {
        let mut ran = 0u64;
        let mut pc = self.pc;
        let stop = loop {
            if ran >= budget {
                break Stop::Budget;
            }
            let index = (pc.wrapping_sub(ROM_BASE) >> 1) as usize;
            let Some(&taken) = self.code.get(index) else {
                break Stop::Trap(Trap::InstructionAccess(pc));
            };
            let taken = if taken.op == Op::Undecoded {
                let at = pc.wrapping_sub(ROM_BASE) as usize;
                let Some(pair) = memory.rom.get(at..at + 2) else {
                    break Stop::Trap(Trap::InstructionAccess(pc));
                };
                let low = u32::from(pair[0]) | u32::from(pair[1]) << 8;
                let decoded = if low & 3 != 3 {
                    decode_short(low)
                } else if let Some(pair) = memory.rom.get(at + 2..at + 4) {
                    decode_long(low | u32::from(pair[0]) << 16 | u32::from(pair[1]) << 24)
                } else {
                    illegal(4)
                };
                self.code[index] = decoded;
                decoded
            } else {
                taken
            };
            ran += 1;
            let (rd, rs1, rs2) = (taken.rd as usize, taken.rs1 as usize, taken.rs2 as usize);
            let imm = taken.imm;
            let next = pc.wrapping_add(u32::from(taken.len));
            macro_rules! x {
                ($index:expr) => {
                    self.x[$index]
                };
            }
            macro_rules! branch {
                ($taken:expr) => {{
                    pc = if $taken { pc.wrapping_add(imm as u32) } else { next };
                    continue;
                }};
            }
            macro_rules! trap {
                ($result:expr) => {
                    match $result {
                        Ok(value) => value,
                        Err(trap) => break Stop::Trap(trap),
                    }
                };
            }
            match taken.op {
                Op::Lui => x!(rd) = imm as u32,
                Op::Auipc => x!(rd) = pc.wrapping_add(imm as u32),
                Op::Jal => {
                    x!(rd) = next;
                    x!(0) = 0;
                    pc = pc.wrapping_add(imm as u32);
                    continue;
                }
                Op::Jalr => {
                    let target = x!(rs1).wrapping_add(imm as u32) & !1;
                    x!(rd) = next;
                    x!(0) = 0;
                    pc = target;
                    continue;
                }
                Op::Beq => branch!(x!(rs1) == x!(rs2)),
                Op::Bne => branch!(x!(rs1) != x!(rs2)),
                Op::Blt => branch!((x!(rs1) as i32) < (x!(rs2) as i32)),
                Op::Bge => branch!((x!(rs1) as i32) >= (x!(rs2) as i32)),
                Op::Bltu => branch!(x!(rs1) < x!(rs2)),
                Op::Bgeu => branch!(x!(rs1) >= x!(rs2)),
                Op::Lb => x!(rd) = trap!(memory.load::<1>(x!(rs1).wrapping_add(imm as u32)))[0] as i8 as i32 as u32,
                Op::Lbu => x!(rd) = u32::from(trap!(memory.load::<1>(x!(rs1).wrapping_add(imm as u32)))[0]),
                Op::Lh => x!(rd) = i16::from_le_bytes(trap!(memory.load::<2>(x!(rs1).wrapping_add(imm as u32)))) as i32 as u32,
                Op::Lhu => x!(rd) = u32::from(u16::from_le_bytes(trap!(memory.load::<2>(x!(rs1).wrapping_add(imm as u32))))),
                Op::Lw => x!(rd) = u32::from_le_bytes(trap!(memory.load::<4>(x!(rs1).wrapping_add(imm as u32)))),
                Op::Sb => trap!(memory.store(x!(rs1).wrapping_add(imm as u32), [x!(rs2) as u8])),
                Op::Sh => trap!(memory.store(x!(rs1).wrapping_add(imm as u32), (x!(rs2) as u16).to_le_bytes())),
                Op::Sw => trap!(memory.store(x!(rs1).wrapping_add(imm as u32), x!(rs2).to_le_bytes())),
                Op::Addi => x!(rd) = x!(rs1).wrapping_add(imm as u32),
                Op::Slti => x!(rd) = u32::from((x!(rs1) as i32) < imm),
                Op::Sltiu => x!(rd) = u32::from(x!(rs1) < imm as u32),
                Op::Xori => x!(rd) = x!(rs1) ^ imm as u32,
                Op::Ori => x!(rd) = x!(rs1) | imm as u32,
                Op::Andi => x!(rd) = x!(rs1) & imm as u32,
                Op::Slli => x!(rd) = x!(rs1) << (imm & 31),
                Op::Srli => x!(rd) = x!(rs1) >> (imm & 31),
                Op::Srai => x!(rd) = ((x!(rs1) as i32) >> (imm & 31)) as u32,
                Op::Add => x!(rd) = x!(rs1).wrapping_add(x!(rs2)),
                Op::Sub => x!(rd) = x!(rs1).wrapping_sub(x!(rs2)),
                Op::Sll => x!(rd) = x!(rs1) << (x!(rs2) & 31),
                Op::Slt => x!(rd) = u32::from((x!(rs1) as i32) < (x!(rs2) as i32)),
                Op::Sltu => x!(rd) = u32::from(x!(rs1) < x!(rs2)),
                Op::Xor => x!(rd) = x!(rs1) ^ x!(rs2),
                Op::Srl => x!(rd) = x!(rs1) >> (x!(rs2) & 31),
                Op::Sra => x!(rd) = ((x!(rs1) as i32) >> (x!(rs2) & 31)) as u32,
                Op::Or => x!(rd) = x!(rs1) | x!(rs2),
                Op::And => x!(rd) = x!(rs1) & x!(rs2),
                Op::Mul => x!(rd) = x!(rs1).wrapping_mul(x!(rs2)),
                Op::Mulh => x!(rd) = ((i64::from(x!(rs1) as i32) * i64::from(x!(rs2) as i32)) >> 32) as u32,
                Op::Mulhsu => x!(rd) = ((i64::from(x!(rs1) as i32) * i64::from(x!(rs2))) >> 32) as u32,
                Op::Mulhu => x!(rd) = ((u64::from(x!(rs1)) * u64::from(x!(rs2))) >> 32) as u32,
                Op::Div => {
                    let (a, b) = (x!(rs1) as i32, x!(rs2) as i32);
                    x!(rd) = if b == 0 { u32::MAX } else { a.wrapping_div(b) as u32 };
                }
                Op::Divu => {
                    let (a, b) = (x!(rs1), x!(rs2));
                    x!(rd) = if b == 0 { u32::MAX } else { a / b };
                }
                Op::Rem => {
                    let (a, b) = (x!(rs1) as i32, x!(rs2) as i32);
                    x!(rd) = if b == 0 { a as u32 } else { a.wrapping_rem(b) as u32 };
                }
                Op::Remu => {
                    let (a, b) = (x!(rs1), x!(rs2));
                    x!(rd) = if b == 0 { a } else { a % b };
                }
                Op::Nop => {}
                Op::Ecall => {
                    pc = next;
                    break Stop::Call;
                }
                Op::Ebreak => break Stop::Trap(Trap::Breakpoint),
                Op::Mret => {
                    pc = self.mepc;
                    self.mstatus = (self.mstatus & !MIE) | if self.mstatus & MPIE != 0 { MIE } else { 0 } | MPIE;
                    break Stop::Interrupts;
                }
                Op::Wfi => {
                    pc = next;
                    break Stop::Wait;
                }
                Op::Csrrw | Op::Csrrs | Op::Csrrc | Op::Csrrwi | Op::Csrrsi | Op::Csrrci => {
                    let number = imm as u32 & 0xfff;
                    let old = self.csr_read(number);
                    let operand = if matches!(taken.op, Op::Csrrw | Op::Csrrs | Op::Csrrc) { x!(rs1) } else { rs1 as u32 };
                    let (new, writes) = match taken.op {
                        Op::Csrrw | Op::Csrrwi => (operand, true),
                        Op::Csrrs | Op::Csrrsi => (old | operand, rs1 != 0),
                        _ => (old & !operand, rs1 != 0),
                    };
                    if writes {
                        self.csr_write(number, new);
                    }
                    x!(rd) = old;
                    x!(0) = 0;
                    if writes && number == 0x300 {
                        pc = next;
                        break Stop::Interrupts;
                    }
                }
                Op::LrW => {
                    let address = x!(rs1);
                    x!(rd) = u32::from_le_bytes(trap!(memory.load::<4>(address)));
                    self.reservation = Some(address);
                }
                Op::ScW => {
                    let address = x!(rs1);
                    if self.reservation == Some(address) {
                        trap!(memory.store(address, x!(rs2).to_le_bytes()));
                        x!(rd) = 0;
                    } else {
                        x!(rd) = 1;
                    }
                    self.reservation = None;
                }
                Op::AmoSwap | Op::AmoAdd | Op::AmoXor | Op::AmoAnd | Op::AmoOr | Op::AmoMin | Op::AmoMax | Op::AmoMinu | Op::AmoMaxu => {
                    let address = x!(rs1);
                    let old = u32::from_le_bytes(trap!(memory.load::<4>(address)));
                    let with = x!(rs2);
                    let new = match taken.op {
                        Op::AmoSwap => with,
                        Op::AmoAdd => old.wrapping_add(with),
                        Op::AmoXor => old ^ with,
                        Op::AmoAnd => old & with,
                        Op::AmoOr => old | with,
                        Op::AmoMin => (old as i32).min(with as i32) as u32,
                        Op::AmoMax => (old as i32).max(with as i32) as u32,
                        Op::AmoMinu => old.min(with),
                        _ => old.max(with),
                    };
                    trap!(memory.store(address, new.to_le_bytes()));
                    x!(rd) = old;
                }
                Op::Flw => self.f[rd] = u32::from_le_bytes(trap!(memory.load::<4>(x!(rs1).wrapping_add(imm as u32)))),
                Op::Fsw => trap!(memory.store(x!(rs1).wrapping_add(imm as u32), self.f[rs2].to_le_bytes())),
                Op::Fmadd => self.f[rd] = bits(float(self.f[rs1]).mul_add(float(self.f[rs2]), float(self.f[taken.extra as usize]))),
                Op::Fmsub => self.f[rd] = bits(float(self.f[rs1]).mul_add(float(self.f[rs2]), -float(self.f[taken.extra as usize]))),
                Op::Fnmsub => self.f[rd] = bits((-float(self.f[rs1])).mul_add(float(self.f[rs2]), float(self.f[taken.extra as usize]))),
                Op::Fnmadd => self.f[rd] = bits((-float(self.f[rs1])).mul_add(float(self.f[rs2]), -float(self.f[taken.extra as usize]))),
                Op::Fadd => self.f[rd] = bits(float(self.f[rs1]) + float(self.f[rs2])),
                Op::Fsub => self.f[rd] = bits(float(self.f[rs1]) - float(self.f[rs2])),
                Op::Fmul => self.f[rd] = bits(float(self.f[rs1]) * float(self.f[rs2])),
                Op::Fdiv => self.f[rd] = bits(float(self.f[rs1]) / float(self.f[rs2])),
                Op::Fsqrt => self.f[rd] = bits(float(self.f[rs1]).sqrt()),
                Op::Fsgnj => self.f[rd] = (self.f[rs1] & 0x7fff_ffff) | (self.f[rs2] & 0x8000_0000),
                Op::Fsgnjn => self.f[rd] = (self.f[rs1] & 0x7fff_ffff) | (!self.f[rs2] & 0x8000_0000),
                Op::Fsgnjx => self.f[rd] = self.f[rs1] ^ (self.f[rs2] & 0x8000_0000),
                Op::Fmin | Op::Fmax => {
                    let (a, b) = (float(self.f[rs1]), float(self.f[rs2]));
                    self.f[rd] = if a.is_nan() && b.is_nan() {
                        NAN
                    } else if a.is_nan() {
                        self.f[rs2]
                    } else if b.is_nan() {
                        self.f[rs1]
                    } else if a == b {
                        // Zero below zero: the one with the sign is the smaller.
                        let negative = self.f[rs1] | self.f[rs2];
                        let positive = self.f[rs1] & self.f[rs2];
                        if taken.op == Op::Fmin {
                            negative
                        } else {
                            positive
                        }
                    } else if (a < b) == (taken.op == Op::Fmin) {
                        self.f[rs1]
                    } else {
                        self.f[rs2]
                    };
                }
                Op::FcvtWS | Op::FcvtWuS => {
                    let value = float(self.f[rs1]);
                    let mode = if taken.extra == 7 { ((self.fcsr >> 5) & 7) as u8 } else { taken.extra };
                    let whole = rounded(value, mode);
                    x!(rd) = if taken.op == Op::FcvtWS {
                        if value.is_nan() {
                            i32::MAX as u32
                        } else {
                            whole.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32 as u32
                        }
                    } else if value.is_nan() {
                        u32::MAX
                    } else {
                        whole.clamp(0.0, f64::from(u32::MAX)) as u32
                    };
                }
                Op::FmvXW => x!(rd) = self.f[rs1],
                Op::Feq => x!(rd) = u32::from(float(self.f[rs1]) == float(self.f[rs2])),
                Op::Flt => x!(rd) = u32::from(float(self.f[rs1]) < float(self.f[rs2])),
                Op::Fle => x!(rd) = u32::from(float(self.f[rs1]) <= float(self.f[rs2])),
                Op::Fclass => {
                    let raw = self.f[rs1];
                    let value = float(raw);
                    let negative = raw >> 31 != 0;
                    x!(rd) = if value.is_nan() {
                        if raw & 0x0040_0000 != 0 {
                            1 << 9
                        } else {
                            1 << 8
                        }
                    } else if value.is_infinite() {
                        if negative {
                            1
                        } else {
                            1 << 7
                        }
                    } else if value == 0.0 {
                        if negative {
                            1 << 3
                        } else {
                            1 << 4
                        }
                    } else if value.is_subnormal() {
                        if negative {
                            1 << 2
                        } else {
                            1 << 5
                        }
                    } else if negative {
                        1 << 1
                    } else {
                        1 << 6
                    };
                }
                Op::FcvtSW => self.f[rd] = (x!(rs1) as i32 as f32).to_bits(),
                Op::FcvtSWu => self.f[rd] = (x!(rs1) as f32).to_bits(),
                Op::FmvWX => self.f[rd] = x!(rs1),
                Op::Illegal | Op::Undecoded => {
                    let at = pc.wrapping_sub(ROM_BASE) as usize;
                    let raw = memory.rom.get(at..at + 4).map_or(0, |bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
                    break Stop::Trap(Trap::IllegalInstruction(if taken.len == 2 { raw & 0xffff } else { raw }));
                }
            }
            x!(0) = 0;
            pc = next;
        };
        self.x[0] = 0;
        self.pc = pc;
        self.count += ran;
        (ran, stop)
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}
