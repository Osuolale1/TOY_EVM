use crate::{Evm, opcodes::Opcode, operations::arith::*};

pub type OpcodeFN = fn(&mut Evm);

fn noop(_evm: &mut Evm) {}

pub fn build_jump_table() -> [OpcodeFN; 256] {
    let mut jump_table = [noop as OpcodeFN; 256];

    jump_table[Opcode::STOP as usize] = stop;
    jump_table[Opcode::ADD as usize] = add;
    jump_table[Opcode::MUL as usize] = mul;
    jump_table[Opcode::SUB as usize] = sub;
    jump_table[Opcode::DIV as usize] = div;
    jump_table[Opcode::SDIV as usize] = sdiv;
    jump_table[Opcode::MOD as usize] = modulo;
    jump_table[Opcode::ADDMOD as usize] = addmod;
    jump_table[Opcode::MULMOD as usize] = mulmod;
    jump_table[Opcode::EXP as usize] = exp;
    jump_table[Opcode::SIGNEXTEND as usize] = signextend;

    jump_table[Opcode::LT as usize] = lt;
    jump_table[Opcode::GT as usize] = gt;
    jump_table[Opcode::SLT as usize] = slt;
    jump_table[Opcode::SGT as usize] = sgt;
    jump_table[Opcode::EQ as usize] = eq;
    jump_table[Opcode::ISZERO as usize] = iszero;
    jump_table[Opcode::AND as usize] = and;
    jump_table[Opcode::OR as usize] = or;
    jump_table[Opcode::XOR as usize] = xor;
    jump_table[Opcode::NOT as usize] = not;

    jump_table[Opcode::PUSH1 as usize] = push_1;
    jump_table[Opcode::MSTORE as usize] = mstore;
    jump_table[Opcode::MLOAD as usize] = mload;

    jump_table
}
