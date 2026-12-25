use std::{
    io::{self, BufRead, IsTerminal, Write},
    process::ExitCode,
};

use ruje::reader::{Reader, SourcePosition};

fn repl(
    mut input: impl BufRead,
    mut output: impl Write,
    mut diagnostics: impl Write,
    interactive: bool,
) -> io::Result<bool> {
    if interactive {
        writeln!(output, "Welcome to Ruje!")?;
    }

    let mut buffer = String::new();
    let mut origin = SourcePosition::default();
    let mut pending = None;
    let mut had_error = false;
    loop {
        if interactive {
            output.write_all(if pending.is_some() {
                b"...> "
            } else {
                b"ruje> "
            })?;
            output.flush()?;
        }
        if input.read_line(&mut buffer)? == 0 {
            if let Some(error) = pending {
                writeln!(diagnostics, "Error: {error}")?;
                had_error = true;
            }
            return Ok(had_error);
        }

        let mut reader = Reader::with_origin(&buffer, origin);
        loop {
            let before = reader.position();
            match reader.read_next() {
                Ok(Some(form)) => writeln!(output, "{form}")?,
                Ok(None) => {
                    origin.advance(&buffer);
                    buffer.clear();
                    pending = None;
                    break;
                }
                Err(error) if error.is_incomplete() => {
                    // Keep the unfinished form, but don't repeat any forms already printed.
                    origin.advance(&buffer[..before]);
                    buffer.drain(..before);
                    pending = Some(error);
                    break;
                }
                Err(error) => {
                    writeln!(diagnostics, "Error: {error}")?;
                    had_error = true;
                    origin.advance(&buffer);
                    buffer.clear();
                    pending = None;
                    break;
                }
            }
        }
    }
}

fn main() -> ExitCode {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let stderr = io::stderr();
    let interactive = stdin.is_terminal() && stdout.is_terminal();

    match repl(stdin.lock(), stdout.lock(), stderr.lock(), interactive) {
        Ok(true) if !interactive => ExitCode::FAILURE,
        Ok(_) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(stderr.lock(), "Error: {error}");
            ExitCode::FAILURE
        }
    }
}
