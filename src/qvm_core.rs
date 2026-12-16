//! Shared QVM core implementation, compiled both as a standalone crate
//! and as an internal module of the reference CLI. Keeping one source tree
//! avoids a crates.io dependency before the core is published.

#[path = "qvm_core_embedded/environment.rs"]
pub mod environment;
#[path = "qvm_core_embedded/call_stack.rs"]
pub mod call_stack;
#[path = "qvm_core_embedded/codec.rs"]
pub mod codec;
#[path = "qvm_core_embedded/error.rs"]
pub mod error;
#[path = "qvm_core_embedded/gas.rs"]
pub mod gas;
#[path = "qvm_core_embedded/instruction.rs"]
pub mod instruction;
#[path = "qvm_core_embedded/limits.rs"]
pub mod limits;
#[path = "qvm_core_embedded/stack.rs"]
pub mod stack;
#[path = "qvm_core_embedded/value.rs"]
pub mod value;
#[path = "qvm_core_embedded/verifier.rs"]
pub mod verifier;
#[path = "qvm_core_embedded/vm.rs"]
pub mod vm;

pub use call_stack::{CallFrame, CallStack};
pub use codec::{decode_program, encode_program};
pub use environment::Environment;
pub use error::{VmError, VmResult};
pub use gas::GasMeter;
pub use instruction::{Instruction, Program};
pub use limits::Limits;
pub use value::Value;
pub use verifier::{verify, VerifiedProgram};
pub use vm::{Execution, Vm};
