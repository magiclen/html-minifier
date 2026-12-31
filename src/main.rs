use std::{
    env,
    io::{self, BufRead, BufWriter, Write},
    process::ExitCode,
};

use html_minifier::{HTMLMinifierError, HTMLMinifierHelper};

fn minify_stdin() -> Result<(), HTMLMinifierError> {
    let mut input = io::stdin().lock();
    let mut output = BufWriter::new(io::stdout().lock());
    let mut minifier = HTMLMinifierHelper::new();

    loop {
        let chunk = match input.fill_buf() {
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };

        if chunk.is_empty() {
            break;
        }

        minifier.digest(chunk, &mut output)?;
        let len = chunk.len();
        input.consume(len);
    }

    minifier.finish(&mut output)?;
    output.flush()?;

    Ok(())
}

fn main() -> ExitCode {
    const USAGE: &str = "Usage: html-minifier < input.html > output.html";

    if let Some(arg) = env::args_os().nth(1) {
        if arg == "-h" || arg == "--help" {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }

        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    }

    match minify_stdin() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("html-minifier: {err}");
            ExitCode::FAILURE
        },
    }
}
