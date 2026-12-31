use std::process::ExitCode;

use verdigris_server::Server;

fn main() -> ExitCode {
    Server::run_program()
}

// no test_usage necessary
