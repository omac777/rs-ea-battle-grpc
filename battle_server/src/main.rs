//! Binary entry point. The reusable halves (stubs, service, TLS setup) live in the
//! library so the integration tests drive a real server rather than a copy of its
//! logic. Environment variable names match the tonic baseline so an existing
//! deployment bundle needs no change.

use std::net::TcpListener;

use battle_server::{build_server, install_crypto_provider, server_credentials};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    install_crypto_provider();

    // TLS material and the bind address come from the environment so no
    // host-specific path is compiled in. Both certificate variables default to
    // files next to the binary, the layout used when the service is deployed
    // alongside its own bundle.
    let cert_path =
        std::env::var("BATTLE_TLS_CERT").unwrap_or_else(|_| "fullchain.pem".to_string());
    let key_path = std::env::var("BATTLE_TLS_KEY").unwrap_or_else(|_| "private.key".to_string());
    let listen_addr = std::env::var("BATTLE_LISTEN").unwrap_or_else(|_| "0.0.0.0:3777".to_string());
    // Public hostname, used only in the startup line.
    let public_host = std::env::var("BATTLE_PUBLIC_HOST").unwrap_or_else(|_| {
        listen_addr
            .rsplit_once(':')
            .map_or(listen_addr.clone(), |(host, _)| host.to_string())
    });

    let credentials = server_credentials(std::fs::read(&cert_path)?, std::fs::read(&key_path)?)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;

    // The socket is bound with std because Http2Listener::tcp takes a std listener
    // on this rev.
    let socket = TcpListener::bind(&listen_addr)?;
    let bound = socket.local_addr()?;
    println!(
        "gRPC battle_server running on https://{bound}  (accessible via https://{public_host}:{})",
        bound.port()
    );

    let (server, listener) = build_server(socket, credentials)
        .map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;

    // Shutdown. `Server::serve_with_shutdown` does the GOAWAY-then-drain sequence
    // but is `pub(crate)` at this rev, so the only public way to stop is to abandon
    // the `serve` future, which closes the listening socket and every connection
    // still open. In-flight RPCs are not drained; a client mid-stream sees the call
    // terminated. That is still an improvement over the tonic baseline, which had no
    // stop path short of killing the process.
    //
    // Racing these two futures is safe because `serve` owns the listener and the
    // accept loop, and nothing here is mid-message on a client stream. Dropping the
    // serve future is not the same hazard as dropping a stream `recv` or `send`.
    tokio::select! {
        result = server.serve(listener) => {
            // serve only returns when accept fails, since otherwise it runs until the
            // future is dropped. Propagating the error keeps a bind or transport
            // failure visible rather than silent.
            result?;
        }
        signal = tokio::signal::ctrl_c() => {
            signal?;
            println!("shutting down");
        }
    }

    Ok(())
}
