// Include generated gRPC code
mod battle {
    include!(concat!(env!("OUT_DIR"), "/battle.rs"));
}

use battle::battle_stream_server::BattleStream;
use battle::battle_stream_server::BattleStreamServer;
use battle::BattleElement;
use battle::BattleElementAck;

use tonic::Request;
use tonic::Response;
use tonic::Status;
use tonic::Streaming;
use tonic::body::Body;
use tonic::service::Routes;

use std::sync::Arc;

use hyper::server::conn::http2::Builder;
use hyper_util::{
    rt::{TokioExecutor, TokioIo},
    service::TowerToHyperService,
};

use tower::ServiceExt;
use tower_http::ServiceBuilderExt;

use tokio_stream::wrappers::ReceiverStream;
use tokio::net::TcpListener;
use tokio_rustls::{
    rustls::{
        pki_types::{pem::PemObject as _, CertificateDer, PrivateKeyDer},
        ServerConfig,
    },
    TlsAcceptor,
};

// Identity constants (u8)
const UAP: u8 = 0;
const FRIEND_SOLDIER: u8 = 1;
const FOE_SOLDIER: u8 = 2;
const FRIEND_ARTILLERY: u8 = 3;
const FOE_ARTILLERY: u8 = 4;
const FRIEND_DRONE: u8 = 5;
const FOE_DRONE: u8 = 6;

fn is_valid_identity(id: u8) -> bool {
    id <= FOE_DRONE
}

// Shared battle element for broadcasting
type BattleUpdate = (f32, f32, f32, u8);

// ===== gRPC Service =====
#[derive(Debug, Default)]
pub struct BattleService;

#[tonic::async_trait]
impl BattleStream for BattleService {
    type StreamElementsStream = ReceiverStream<Result<BattleElementAck, Status>>;
    
    async fn stream_elements(
        &self,
        request: Request<Streaming<BattleElement>>,
    ) -> Result<Response<Self::StreamElementsStream>, Status> {
        let mut in_stream = request.into_inner();
        let (tx, rx) = tokio::sync::mpsc::channel(10);

        tokio::spawn(async move {
	    while let Ok(Some(element)) = in_stream.message().await {
                let identity_u32 = element.identity;
                if identity_u32 > u8::MAX as u32 {
                    // Invalid identity
                    continue;
                }
                let identity = identity_u32 as u8;
                if !is_valid_identity(identity) {
                    continue;
                }

                // Recompute b3sum over (x, y, z, identity)
                let mut hasher = blake3::Hasher::new();
                hasher.update(&element.x.to_le_bytes());
                hasher.update(&element.y.to_le_bytes());
                hasher.update(&element.z.to_le_bytes());
                hasher.update(&[identity]);
		let computed_hash = hasher.finalize();
		let computed_b3sum = computed_hash.as_bytes();
		let is_valid = computed_b3sum == element.b3sum.as_slice();

                let ack = BattleElementAck {
                    x: element.x,
                    y: element.y,
                    z: element.z,
                    identity: element.identity,
                    b3sum: element.b3sum.clone(),
                };

                if is_valid {
		    println!("BattleElement is valid. We should broadcast it to web ui.");
                }

                // Always echo back (client checks b3sum match)
                let _ = tx.send(Ok(ack)).await;
            }
        });

        let out_stream = ReceiverStream::new(rx);
        Ok(Response::new(out_stream))
    }
}

#[derive(Debug)]
struct ConnInfo {
    addr: std::net::SocketAddr,
    certificates: Vec<CertificateDer<'static>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // TLS material comes from the environment so no host-specific path is baked in.
    // Both default to files next to the binary, which is the layout used when the
    // service is deployed alongside its own certificate bundle.
    let cert_path =
        std::env::var("BATTLE_TLS_CERT").unwrap_or_else(|_| "fullchain.pem".to_string());
    let key_path = std::env::var("BATTLE_TLS_KEY").unwrap_or_else(|_| "private.key".to_string());
    let listen_addr =
        std::env::var("BATTLE_LISTEN").unwrap_or_else(|_| "0.0.0.0:3777".to_string());
    // Public hostname reported at startup, used only for the log line.
    let public_host =
        std::env::var("BATTLE_PUBLIC_HOST").unwrap_or_else(|_| listen_addr.clone());

    let server_certs = {
        let fd = std::fs::File::open(&cert_path)?;
	let mut buf = std::io::BufReader::new(&fd);
	CertificateDer::pem_reader_iter(&mut buf).collect::<Result<Vec<_>, _>>()?
    };
    let server_key = {
        let fd = std::fs::File::open(&key_path)?;
        let mut buf = std::io::BufReader::new(&fd);
        PrivateKeyDer::from_pem_reader(&mut buf)?
    };

    // rustls 0.23.49 deprecated both ServerConfig::builder and the ring provider, the latter
    // because ring has no post-quantum key exchange. This project selects ring deliberately
    // through the tls-ring feature, so the provider is named here rather than resolved from
    // the process default, which is what the deprecated builder() did internally.
    #[allow(deprecated)]
    let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
    let mut tls_server_config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(server_certs, server_key)?;
    tls_server_config.alpn_protocols = vec![b"h2".to_vec()];

    let server = BattleService::default();
    let svc = Routes::new(BattleStreamServer::new(server)).prepare();
    let http = Builder::new(TokioExecutor::new());
    let listener = TcpListener::bind(&listen_addr).await?;
    println!("gRPC battle_server running on https://{listen_addr}  (accessible via https://{public_host}:{port})",
        port = listen_addr.rsplit(':').next().unwrap_or("3777"));

    let tls_acceptor = TlsAcceptor::from(Arc::new(tls_server_config));
    loop {
        let (conn, addr) = match listener.accept().await {
            Ok(incoming) => incoming,
            Err(e) => {
                eprintln!("Error accepting connection: {e}");
                continue;
            }
        };

        let http_spwn = http.clone();
        let tls_acceptor_spwn = tls_acceptor.clone();
        let svc_spwn = svc.clone();

        tokio::spawn(async move {
            let mut certificates = Vec::new();

            let conn_spwn = tls_acceptor_spwn
                .accept_with(conn, |info| {
                    if let Some(certs) = info.peer_certificates() {
                        for cert in certs {
                            certificates.push(cert.clone());
                        }
                    }
                })
                .await
                .unwrap();

            let svc_spwn_2 = tower::ServiceBuilder::new()
                .add_extension(Arc::new(ConnInfo { addr, certificates }))
                .service(svc_spwn);

            http_spwn.serve_connection(
                TokioIo::new(conn_spwn),
                TowerToHyperService::new(
                    svc_spwn_2.map_request(|req: http::Request<_>| req.map(Body::new)),
                ),
            )
            .await
            .unwrap();
        });
    }
}
