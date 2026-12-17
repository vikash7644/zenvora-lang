use qorvynt_qvm_core::{CallFrame, CallStack, Environment, Limits, VmError};

fn frame(return_ip: usize) -> CallFrame {
    CallFrame {
        return_ip,
        stack_base: return_ip + 10,
        local_base: return_ip + 20,
        argument_count: 2,
        caller_environment: Environment::new(),
    }
}

#[test]
fn nested_frames_restore_every_caller_field() {
    let caller = frame(7);
    let callee = frame(19);
    let mut calls = CallStack::new(&Limits::default());

    calls.push(caller.clone()).unwrap();
    calls.push(callee.clone()).unwrap();

    assert_eq!(calls.depth(), 2);
    assert_eq!(calls.current(), Some(&callee));
    assert_eq!(calls.pop().unwrap(), callee);
    assert_eq!(calls.current(), Some(&caller));
    assert_eq!(calls.pop().unwrap(), caller);
    assert!(calls.is_empty());
    assert_eq!(calls.depth(), 0);
}

#[test]
fn call_depth_limit_is_enforced_without_mutating_the_stack() {
    let limits = Limits {
        max_call_depth: 1,
        ..Limits::default()
    };
    let active = frame(3);
    let mut calls = CallStack::new(&limits);
    calls.push(active.clone()).unwrap();

    assert!(matches!(
        calls.push(frame(4)),
        Err(VmError::ResourceLimit {
            resource: "call depth",
            limit: 1
        })
    ));
    assert_eq!(calls.depth(), 1);
    assert_eq!(calls.current(), Some(&active));
}

#[test]
fn zero_call_depth_limit_rejects_the_first_frame() {
    let limits = Limits {
        max_call_depth: 0,
        ..Limits::default()
    };
    let mut calls = CallStack::new(&limits);

    assert!(matches!(
        calls.push(frame(1)),
        Err(VmError::ResourceLimit {
            resource: "call depth",
            limit: 0
        })
    ));
    assert!(calls.is_empty());
}

#[test]
fn returning_without_a_frame_is_rejected() {
    let mut calls = CallStack::new(&Limits::default());
    assert!(matches!(
        calls.pop(),
        Err(VmError::InvalidProgram(message))
            if message.contains("without an active call frame")
    ));
    assert!(calls.is_empty());
}
