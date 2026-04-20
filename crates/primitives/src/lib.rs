use crate::errors::EvmErrors;

pub mod constants;
pub mod errors;
pub mod evm_types;
pub mod memory;
pub mod new;
pub mod stack;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn sub(left: u64, right: u64) -> Result<(), EvmErrors> {
    if right >= left {
        return Err(EvmErrors::StackOverFlow);
    }

    left - right;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn it_doesnt_works() {
        let result = sub(3, 7);
        // assert_ne!(result, 4);
    }
}
