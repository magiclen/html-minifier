use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_html-minifier"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn minifies_stdin_to_stdout() {
    let input = format!(
        "<p>{}中文</p><!-- x --><style>a {{ color: red; }}</style><script>let x = 1;</script>",
        " ".repeat(16_384)
    );
    let result = run(&input);

    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    assert_eq!(result.stdout, html_minifier::minify(&input).unwrap().as_bytes());
}

#[test]
fn reports_incomplete_input() {
    let result = run("<div title='unfinished");

    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("incomplete"));
}
