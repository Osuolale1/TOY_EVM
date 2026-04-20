//This is a an implementation of the `stack` data structure
//! - push
//! pop

use alloy::primitives::U256;

use crate::{constants::MAX_STACK_DEPTH, errors::EvmErrors};

#[derive(Debug, Default, Clone)]
pub struct Stack {
    pub data: Vec<U256>,
}

impl Stack {
    //function introduces a new item to the top of the stack
    pub fn push(&mut self, item: U256) -> Result<(), EvmErrors> {
        if self.data.len() >= MAX_STACK_DEPTH as usize {
            return Err(EvmErrors::StackOverFlow);
        }

        self.data.push(item);
        Ok(())
    }

    //function remove the last line in the stack and returns this
    pub fn pop(&mut self) -> Option<U256> {
        return self.data.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAX_STACK_DEPTH;
    use crate::errors::EvmErrors;
    use alloy::primitives::U256;

    fn sample_b256(val: u8) -> U256 {
        // return val as U256;
        //U256::from_slice(&[val])
      U256::from(val)
    }

    #[test]
    fn test_push_and_pop_single_item() {
        let mut stack = Stack::default();
        let item = sample_b256(1);
        assert!(stack.push(item).is_ok());
        assert_eq!(stack.pop(), Some(item));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_stack_underflow() {
        let mut stack = Stack::default();
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn test_pop_and_push_pop() {
        let mut stack = Stack::default();
        let item = sample_b256(25);
        assert_eq!(stack.pop(), None);
        assert!(stack.push(item).is_ok());
        assert_eq!(stack.pop(), Some(item));
        assert_eq!(stack.pop(), None);
    }
    #[test]
    fn test_stack_overflow() {
        let mut stack = Stack::default();
        let item = sample_b256(2);
        for _ in 0..MAX_STACK_DEPTH {
            assert!(stack.push(item).is_ok());
        }
        // Next push should fail
        let result = stack.push(item);
        assert!(matches!(result, Err(EvmErrors::StackOverFlow)));
    }

    #[test]
    fn test_lifo_order() {
        let mut stack = Stack::default();
        let first = sample_b256(10);
        let second = sample_b256(20);
        stack.push(first).unwrap();
        stack.push(second).unwrap();
        assert_eq!(stack.pop(), Some(second));
        assert_eq!(stack.pop(), Some(first));
        assert_eq!(stack.pop(), None);
    }

    // #[test]
    // fn test_fifo_order() {
    //     let mut stack = Stack::default();
    //     let first = sample_b256(1);
    //     let second = sample_b256(2);
    //     let third = sample_b256(3);
    //     stack.push(first).unwrap();
    //     stack.push(second).unwrap();
    //     stack.push(third).unwrap();
    //     assert_eq!(stack.pop(), Some(first));
    // }
}
