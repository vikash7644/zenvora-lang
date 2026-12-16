//! Standalone execution primitives for the QORVYNT virtual machine.
//!
//! This crate deliberately has no dependencies. It defines the stable runtime
//! boundary (values, instructions, verification, gas, stack and environments)
//! without coupling the VM core to the CLI, filesystem or network.

pub mod call_stack;
pub mod codec;
pub mod environment;
pub mod error;
pub mod gas;
pub mod instruction;
pub mod limits;
pub mod stack;
pub mod value;
pub mod verifier;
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
