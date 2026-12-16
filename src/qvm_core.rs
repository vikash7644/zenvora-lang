//! Shared QVM core implementation, compiled both as a standalone crate
//! and as an internal module of the reference CLI. Keeping one source tree
//! avoids a crates.io dependency before the core is published.

#[path = "../qvm-core/src/environment.rs"]
pub mod environment;
#[path = "../qvm-core/src/error.rs"]
pub mod error;
#[path = "../qvm-core/src/gas.rs"]
pub mod gas;
#[path = "../qvm-core/src/instruction.rs"]
pub mod instruction;
#[path = "../qvm-core/src/limits.rs"]
pub mod limits;
#[path = "../qvm-core/src/stack.rs"]
pub mod stack;
#[path = "../qvm-core/src/value.rs"]
pub mod value;
#[path = "../qvm-core/src/verifier.rs"]
pub mod verifier;
#[path = "../qvm-core/src/vm.rs"]
pub mod vm;

pub use environment::Environment;
pub use error::{VmError, VmResult};
pub use gas::GasMeter;
pub use instruction::{Instruction, Program};
pub use limits::Limits;
pub use value::Value;
pub use verifier::{verify, VerifiedProgram};
pub use vm::{Execution, Vm};
