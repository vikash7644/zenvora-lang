#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_stack: usize,
    pub max_variables: usize,
    pub max_array_items: usize,
    pub max_string_bytes: usize,
    pub max_instructions: usize,
    pub max_call_depth: usize,
    pub max_steps: u64,
    pub max_gas: u64,
}

/// Maximum nested array/map depth accepted by the runtime.
pub const MAX_VALUE_DEPTH: usize = 128;

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_stack: 65_536,
            max_variables: 16_384,
            max_array_items: 100_000,
            max_string_bytes: 1_048_576,
            max_instructions: 1_000_000,
            max_call_depth: 256,
            max_steps: 10_000_000,
            max_gas: 10_000_000,
        }
    }
}
