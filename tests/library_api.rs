use qorvynt::compile_and_run;

#[test]
fn library_compiles_and_executes_qv_source_without_cli_process() {
    let output = compile_and_run("show \\\"hello from library\\\"").unwrap();
    assert_eq!(output, vec!["hello from library".to_string()]);
}

#[test]
fn library_returns_compile_errors_to_the_caller() {
    let error = compile_and_run("show (").unwrap_err();
    assert!(!error.is_empty());
}
