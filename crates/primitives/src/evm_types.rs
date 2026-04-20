//! Module defines core evm types
//!

use alloy::primitives::{Address, B256, U256};
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Transaction {
    pub from: Address,
    pub to: Address,
    pub value: U256,
    pub gas_limit: U256,
    pub nonce: U256,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct BlockEnv {
    pub number: U256,
    pub timestamp: U256,
    pub gas_limit: U256,
    pub base_fee: U256,
    pub coinbase: Address,
    pub difficulty: U256,
    pub chain_id: U256,
    pub block_hash: U256,
}

#[derive(Debug, Clone, Default)]
pub struct EvmAccount {
    pub address: Address,
    pub balance: U256,
    pub nonce: U256,
    pub code: Vec<u8>,
    pub storage_root: B256,
    pub storage_trie: StorageTrie,
}

#[derive(Debug, Clone, Default)]
pub struct StorageTrie {
    pub data: HashMap<U256, U256>,
}

#[derive(Debug, Clone, Default)]
pub struct EvmStorage {
    // this should be called EVMState instead
    pub data: HashMap<Address, EvmAccount>,
}

impl EvmStorage {
    pub fn new_with_data(data: HashMap<Address, EvmAccount>) -> Self {
        Self { data }
    }
}

impl EvmAccount {
    pub fn internal_sstore(&mut self, key: U256, value: U256) {
        self.storage_trie.data.insert(key, value);
    }

    pub fn internal_sload(&self, key: U256) -> U256 {
        self.storage_trie
            .data
            .get(&key)
            .copied()
            .unwrap_or_default()
    }
}
