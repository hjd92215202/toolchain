#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
enum Register {
    R0 = 0, R1, R2, R3, R4, R5, R6, R7,
    R8, R9, R10, R11, R12, R13, R14, R15,
}

#[derive(Debug)]
enum Instruction {
    Add { rd: Register, rs1: Register, rs2: Register },
    Li  { rd: Register, imm: i32 },
    Call { imm: i32 }, // 这里的 imm 是相对于当前 PC 的偏移量
    Ret,
}

impl Instruction {
    fn encode(&self) -> u32 {
        match self {
            // Opcode 0x01: ADD Rd, Rs1, Rs2
            Instruction::Add { rd, rs1, rs2 } => {
                let opcode = 0x01u32;
                (opcode << 26) | ((*rd as u32) << 22) | ((*rs1 as u32) << 18) | ((*rs2 as u32) << 14)
            }
            // Opcode 0x03: LI Rd, Imm18
            Instruction::Li { rd, imm } => {
                let opcode = 0x03u32;
                let imm_mask = (*imm as u32) & 0x3FFFF;
                (opcode << 26) | ((*rd as u32) << 22) | imm_mask
            }
            // Opcode 0x22: CALL Imm26
            Instruction::Call { imm } => {
                let opcode = 0x22u32;
                let imm_mask = (*imm as u32) & 0x3FFFFFF; // 26位立即数用于大范围跳转
                (opcode << 26) | imm_mask
            }
            // Opcode 0x23: RET (直接跳转到 R15 的地址)
            Instruction::Ret => {
                let opcode = 0x23u32;
                opcode << 26 // 其余位留空
            }
        }
    }
}

fn main() {
    let my_code = vec![
        Instruction::Li   { rd: Register::R1, imm: 10 },
        Instruction::Call { imm: 12 },                 // 模拟调用
        Instruction::Add  { rd: Register::R2, rs1: Register::R1, rs2: Register::R1 },
        Instruction::Ret,                              // 模拟返回
    ];

    println!("--- Tang9 Machine Code Generator ---");
    for (pc, instr) in my_code.iter().enumerate() {
        println!("PC 0x{:04X} | {:?} -> 0x{:08X}", pc * 4, instr, instr.encode());
    }
}