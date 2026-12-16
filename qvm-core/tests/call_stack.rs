use qorvynt_qvm_core::{CallFrame, CallStack, Limits, VmError};

fn frame(return_ip: usize) -> CallFrame {
    CallFrame {
        return_ip,
        stack_base: return_ip + 10,
        local_base: return_ip + 20,
        argument_count: 2,
    }
}

#[test]
fn nested_frames_restore_the_previous_caller() {
    let mut calls = CallStack::new(&Limits::default());
    calls.push(frame(7)).unwrap();
    calls.push(frame(19)).unwrap();

    assert_eq!(calls.depth(), 2);
    assert_eq!(calls.current().unwrap().return_ip, 19);
    assert_eq!(calls.pop().unwrap().return_ip, 19);
    assert_eq!(calls.current().unwrap().return_ip, 7);
    assert_eq!(calls.pop().unwrap().return_ip, 7);
    assert!(calls.is_empty());
}

#[test]
fn call_depth_limit_is_enforced_before_push() {
    let limits = Limits {
        max_call_depth: 1,
        ..Limits::default()
    };
    let mut calls = CallStack::new(&limits);
    calls.push(frame(3)).unwrap();

    assert!(matches!(
        calls.push(frame(4)),
        Err(VmError::ResourceLimit {
            resource: "call depth",
            limit: 1
        })
    ));
    assert_eq!(calls.depth(), 1);
}

#[test]
fn returning_without_a_frame_is_rejected() {
    let mut calls = CallStack::new(&Limits::default());
    assert!(
        matches!(calls.pop(), Err(VmError::InvalidProgram(message)) if message.contains("without an active call frame"))
    );
}
