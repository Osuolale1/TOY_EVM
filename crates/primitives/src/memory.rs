//This is an Impl of "Memory" DS
use alloy_primitives::U256;

#[derive(Debug, Default, Clone)]
pub struct Memory {
    data: Vec<u8>,
}

impl Memory {
    /// Create a new memory instance.
    pub fn new() -> Self {
        Memory { data: Vec::new() }
    }
    /// Create a new memory instance with data
    pub fn new_with_data(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// Store 32 bytes (word) into the memory at the given offset.
    pub fn store_word(&mut self, offset: usize, word: U256) {
        let word_as_bytes = word.to_be_bytes::<32>();
        self.data[offset..offset + 4].copy_from_slice(&word_as_bytes);
    }

    /// Load 32 bytes (word) from the memory at the given offset.
    pub fn load_word(&self, offset: usize) -> U256 {
        if offset + 32 > self.data.len() {
            // In a real EVM, this would read from the expanded (zeroed) memory.
            // For simplicity here, return zero if out of bounds.
            return U256::ZERO;
        }

        let word_as_bytes: [u8; 32] = self.data[offset..offset + 32].try_into().unwrap();
        U256::from_be_bytes(word_as_bytes)
    }

    /// Function store a single byte to memory given  and offset
    pub fn store_byte(&mut self, offset: usize, byte: u8) {
        self.data[offset] = byte;
    }

    /// Load a single byte from the memory at the given offset.
    pub fn load_byte(&self, offset: usize) -> u8 {
        self.data[offset]
    }
}

// 1: store word; Store 32 bytes into the memory
// 2: load word; given an offset, read 32 bytes from the memory
// 3: store byte; Store a single byte into the memory
// 4: load byte; given an offset, read 1 byte from the memory
