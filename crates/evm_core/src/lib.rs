pub mod jump_table;
pub mod opcodes;
pub mod operations;

// use std::{default, result};

use alloy::primitives::Address;
use primitives::{
    evm_types::{BlockEnv, EvmStorage, Transaction},
    memory::Memory,
    stack::Stack,
};

use crate::{jump_table::build_jump_table, opcodes::Opcode};

#[derive(Debug, Clone)]
pub struct ExecState {
    pub current_instruction: Opcode,
    pub stack: Stack,
    pub memory: Memory,
    pub storage: EvmStorage,
    pub pc: usize,
    pub status: ProgramExitStatus,
}

impl ExecState {
    pub fn current(evm: &Evm, instruction: Opcode) -> Self {
        Self {
            current_instruction: instruction,
            stack: evm.stack.clone(),
            memory: evm.memory.clone(),
            storage: evm.storage.clone(),
            pc: evm.pc,
            status: ProgramExitStatus::default(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum ProgramExitStatus {
    Success,
    Failure,
    #[default]
    Default,
}

#[derive(Debug, Default, Clone)]
pub struct Evm {
    pub block_env: BlockEnv,
    pub tx: Transaction,
    pub memory: Memory,
    pub stack: Stack,
    pub storage: EvmStorage,
    pub pc: usize,
    pub status: ProgramExitStatus,
}

impl Evm {
    /// function to create an instance of Evm
    pub fn new(
        block_env: BlockEnv,
        tx: Transaction,
        memory: Memory,
        stack: Stack,
        storage: EvmStorage,
    ) -> Self {
        Evm {
            block_env,
            tx,
            memory,
            stack,
            storage,
            pc: 0,
            status: ProgramExitStatus::Failure,
        }
    }

    /// function to setup evm for execution
    /// Note: This EVM does not work with smart contract using logic in the receive function
    pub fn setup_and_run(&mut self) {
        // check is the is a deploy action (is to empty and )
        if self.tx.to == Address::ZERO && !self.tx.data.is_empty() {
            println!("Deploying smart contract");
            // load initcode from calldata to memory
            for (i, d) in self.tx.data.iter().enumerate() {
                self.memory.store_byte(i, *d);
            }

            self.run();
        } else if self.tx.to != Address::ZERO {
            println!("Executing smart contract");
            // load smart contract code from storage to memory
            let touched_contract = self.tx.to;
            for (i, d) in self
                .storage
                .data
                .get(&touched_contract)
                .unwrap()
                .code
                .iter()
                .enumerate()
            {
                self.memory.store_byte(i, *d);
            }

            self.run();
        } else {
            println!("This is not an EVM transaction");
        }
    }

    /// step function for evm execution
    fn step(&mut self) {
        let raw_instruction = self.memory.load_byte(self.pc);
        let instruction = Opcode::from_u8(raw_instruction).unwrap();

        let jump_table = build_jump_table();
        // match instruction {
        //     Opcode::STOP => {
        //         self.status = ProgramExitStatus::Success;
        //     }

        //     Opcode::ADD => {
        //         let a = self.stack.pop().unwrap();
        //         let b = self.stack.pop().unwrap();
        //         self.stack.push(a + b).unwrap();
        //     }
        //     Opcode::MUL => {
        //         let a = self.stack.pop().unwrap();
        //         let b = self.stack.pop().unwrap();
        //         self.stack.push(a * b).unwrap();
        //     }
        //     Opcode::SUB => {
        //         let a = self.stack.pop().unwrap();
        //         let b = self.stack.pop().unwrap();
        //         self.stack.push(a - b).unwrap();
        //     }
        //     Opcode::DIV => {
        //         let a = self.stack.pop().unwrap();
        //         let b = self.stack.pop().unwrap();

        //         if b == U256::ZERO {
        //             self.stack.push(U256::ZERO).unwrap();
        //         } else {
        //             self.stack.push(a / b).unwrap();
        //         }
        //     }

        //     Opcode::SDIV => {
        //         let a = self.stack.pop().unwrap();
        //         let b = self.stack.pop().unwrap();

        //         let a_int = I256::from_limbs(*a.as_limbs());
        //         let b_int = I256::from_limbs(*b.as_limbs());

        //         if b_int == I256::ZERO {
        //             self.stack.push(U256::ZERO).unwrap();
        //         } else {
        //             let result = a_int / b_int;
        //             let result_unsigned = U256::from_limbs(*result.as_limbs());
        //             self.stack.push(result_unsigned).unwrap();
        //         }
        //     }
        //     _ => {}
        // }

        println!(
            "Execution Trace: {:?}",
            ExecState::current(self, instruction.clone())
        );
        // println!("Executing Instruction: {:?}", instruction);

        jump_table[instruction as usize](self);

        // self.pc += 1;
    }

    /// Function to run stored bytecode in memory
    pub fn run(&mut self) {
        while self.status == ProgramExitStatus::Default {
            self.step();
        }
    }
}
