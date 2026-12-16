//! sinfonia — MCP server for the sinfonia contract core (stdio).
//!
//! The contract library stays the vocabulary of record; this
//! binary is its fleet face. Every tool is a pure contract
//! surface: introspection of the contract's constants and
//! tables, validation through its constructors, the codec
//! negotiation, and the deterministic admission decision.
//!
//! Modern era only (2026-07-28) on rmcp: sessions open with
//! `server/discover`; the era guard (see `guard`) refuses a
//! legacy `initialize` at the stdio front door with the typed
//! `-32022` error.
//!
//! Usage:
//! - `sinfonia` — the MCP server (unknown arguments are warned
//!   about and ignored; the server is stateless). At startup it
//!   strictly loads its XDG config file (see `config`): a missing
//!   file means defaults, a malformed file or unknown key is a
//!   startup refusal. The file carries no settings — sinfonia has
//!   no behaviour settings to configure.

#![forbid(unsafe_code)]

mod config;
mod guard;
mod server;

use std::process::ExitCode;
use std::sync::Arc;

use rmcp::ServiceExt;
use rmcp::transport::async_rw::AsyncRwTransport;
use tokio::sync::Mutex;

/// Duplex buffer between the era guard and the SDK service.
const DUPLEX_BUFFER_BYTES: usize = 1024 * 1024;

async fn run() -> std::io::Result<()> {
    let (client_side, server_side) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
    let (server_read, server_write) = tokio::io::split(server_side);
    let (client_read, client_write) = tokio::io::split(client_side);
    let stdout: guard::SharedStdout = Arc::new(Mutex::new(tokio::io::stdout()));

    let handler = server::SinfoniaServer::new();
    let serve = tokio::spawn(async move {
        let transport = AsyncRwTransport::new_server(server_read, server_write);
        match handler.serve(transport).await {
            Ok(running) => running
                .waiting()
                .await
                .map(|_| ())
                .map_err(|e| std::io::Error::other(e.to_string())),
            // The client closed before selecting a lifecycle (a
            // probe, a spawn check): bare EOF is a clean end.
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(e) => Err(std::io::Error::other(e.to_string())),
        }
    });
    let mut pump = tokio::spawn(guard::pump(client_read, Arc::clone(&stdout)));

    let guard_result = guard::run(tokio::io::stdin(), client_write, stdout).await;
    let serve_result = match serve.await {
        Ok(result) => result,
        Err(e) => Err(std::io::Error::other(e.to_string())),
    };
    if tokio::time::timeout(std::time::Duration::from_secs(2), &mut pump)
        .await
        .is_err()
    {
        pump.abort();
    }
    guard_result.and(serve_result)
}

fn main() -> ExitCode {
    if let Err(e) = config::load() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    for arg in &args {
        eprintln!("sinfonia: ignoring unknown arg {arg}");
    }
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("sinfonia: cannot start runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sinfonia: serve loop ended: {e}");
            ExitCode::FAILURE
        }
    }
}
