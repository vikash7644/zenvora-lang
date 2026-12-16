use super::error::{VmError, VmResult};

#[derive(Debug, Clone)]
pub struct GasMeter {
    limit: u64,
    consumed: u64,
}
impl GasMeter {
    pub fn new(limit: u64) -> Self {
        Self { limit, consumed: 0 }
    }
    pub fn limit(&self) -> u64 {
        self.limit
    }
    pub fn consumed(&self) -> u64 {
        self.consumed
    }
    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.consumed)
    }
    pub fn charge(&mut self, amount: u64) -> VmResult<()> {
        let next = self
            .consumed
            .checked_add(amount)
            .ok_or(VmError::GasExhausted { limit: self.limit })?;
        if next > self.limit {
            return Err(VmError::GasExhausted { limit: self.limit });
        }
        self.consumed = next;
        Ok(())
    }
}
