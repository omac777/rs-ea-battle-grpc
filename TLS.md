# TLS

ea_battle speaks gRPC over TLS on both sides. There is no plaintext mode in either binary, and no
certificate path is compiled in: everything comes from the environment.

The underlying API is `grpc_rustls`, the rustls credential crate from the pinned `grpc/grpc-rust`
tree. It replaced the previous arrangement where the server built a `rustls::ServerConfig` by hand
and the client used a transport TLS config object. See [MIGRATION.md](MIGRATION.md). The Rust
snippets below are that API, and both binaries now use it: `battle_server` and `battle_publisher` each
carry their TLS construction in a library function so the integration test drives the same code the
binaries do.

## Environment variables

| Binary | Variable | Default | Used for |
|---|---|---|---|
| `battle_server` | `BATTLE_TLS_CERT` | `fullchain.pem` | Path to the PEM certificate chain this server presents. |
| `battle_server` | `BATTLE_TLS_KEY` | `private.key` | Path to the PEM private key matching that chain. |
| `battle_publisher` | `BATTLE_TLS_CERT` | `fullchain.pem` | Path to the PEM certificate the publisher trusts for the server. |
| `battle_publisher` | `BATTLE_HOST` | `127.0.0.1` | Server host. Also the TLS SNI value and the name checked against the certificate. |
| `battle_publisher` | `BATTLE_PORT` | `3777` | Server port. |

The variable names are the project's stable contract and are unchanged by the migration. What
changed is what the program does with the file contents: `grpc_rustls::Identity::from_pem` takes the
certificate bytes and the key bytes together, and `grpc_rustls::RootCertificates::from_pem` takes
the trusted PEM, so the files are read and handed over as buffers rather than parsed into a
`rustls` config by the application.

Defaults are relative paths, so both binaries pick up `./fullchain.pem` and `./private.key` from
the current working directory if nothing is set. That is convenient for a test directory and wrong
for a service, so set absolute paths in deployment.

Nothing under `.gitignore`'s TLS patterns may be committed. The repo excludes `*.pem`, `*.key`,
`*.crt`, `fullchain.pem`, and `private.key` for exactly this reason. Do not weaken those rules.

## Throwaway certificate for local testing

A single self-signed certificate is enough for a loopback run. Generate one in a scratch directory,
not in the repo:

```sh
mkdir -p "$HOME/.local/share/battle-tls-local" && cd "$HOME/.local/share/battle-tls-local"

openssl req -x509 -newkey rsa:2048 -nodes -days 1 \
  -keyout private.key -out fullchain.pem \
  -subj "/CN=127.0.0.1" \
  -addext "subjectAltName=IP:127.0.0.1"

chmod 600 private.key
```

This was checked against the OpenSSL 4.0.1 build on this machine. The details that matter:

- `-x509` makes openssl emit a certificate directly instead of a signing request. `-days 1` keeps a
  leaked test certificate short-lived.
- `-nodes` leaves the key unencrypted, which the binaries require. There is no passphrase prompt in
  either program, so an encrypted key just fails to load.
- `subjectAltName` is not optional. `openssl req -x509` without it produces a certificate with no
  SAN, and rustls ignores the common name when looking for a match, so verification fails with an
  error about the server name or certificate not matching.
- The SAN type must match how the publisher connects. `BATTLE_HOST=127.0.0.1` needs `IP:127.0.0.1`.
  A hostname needs `DNS:name`. Both are allowed in one certificate:

```sh
openssl req -x509 -newkey rsa:2048 -nodes -days 1 \
  -keyout private.key -out fullchain.pem \
  -subj "/CN=titan.local" \
  -addext "subjectAltName=DNS:titan.local,DNS:localhost,IP:127.0.0.1"
```

ECDSA works too and is much faster to generate on this board:

```sh
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 1 \
  -keyout private.key -out fullchain.pem \
  -subj "/CN=127.0.0.1" \
  -addext "subjectAltName=IP:127.0.0.1"
```

Both `openssl req -newkey rsa` and `-newkey ec` with `-nodes` write a PKCS#8 `BEGIN PRIVATE KEY`,
which `grpc_rustls` accepts: its key parser takes PKCS#1, PKCS#8, and SEC1 PEM blocks. A key
protected by a PEM passphrase is not accepted, and a provider whose suites do not survive
`grpc-rustls`'s filter is rejected with an error naming the security policy.

Confirm the certificate looks like what you intended:

```sh
openssl x509 -in fullchain.pem -noout -subject -issuer -dates -ext subjectAltName
```

## Running with it

Two shells, absolute paths, so neither binary depends on the working directory:

```sh
# shell 1
BATTLE_LISTEN=127.0.0.1:3777 \
BATTLE_TLS_CERT="$HOME/.local/share/battle-tls-local/fullchain.pem" \
BATTLE_TLS_KEY="$HOME/.local/share/battle-tls-local/private.key" \
BATTLE_PUBLIC_HOST=titan.example.net \
./target/release/battle_server

# shell 2
BATTLE_HOST=127.0.0.1 BATTLE_PORT=3777 \
BATTLE_TLS_CERT="$HOME/.local/share/battle-tls-local/fullchain.pem" \
./target/release/battle_publisher
```

Here `BATTLE_TLS_CERT` is the same file on both lines for a different reason on each: it is the
server's own identity chain, and it is the publisher's trusted certificate. Reusing one self-signed
file for both roles is fine for a test and is not a pattern to carry into a deployment.

`BATTLE_PUBLIC_HOST` affects only the startup message. Set it to the name clients actually use so
the log line is not misleading. It does not change binding or verification.

## Client trust configuration

The publisher trusts exactly the PEM in `BATTLE_TLS_CERT` and nothing else. In `grpc_rustls` terms:

```rust
use std::sync::Arc;

use grpc::client::Channel;
use grpc::credentials::ChannelCredentials;
use grpc_rustls::RootCertificates;
use grpc_rustls::StaticProvider;
use grpc_rustls::client::ClientTlsConfig;
use grpc_rustls::client::RustlsChannelCredentials;

// rustls has no crypto provider until one is installed. grpc-rustls builds it without
// default features, so skipping this yields "No crypto provider installed" from the
// credentials constructor. This project uses ring; aws-lc-rs is what upstream
// examples select and it wants precompiled platform asm, which riscv64 lacks.
let _ = rustls::crypto::ring::default_provider().install_default();

// cert_path is $BATTLE_TLS_CERT, host and port are $BATTLE_HOST and $BATTLE_PORT
let ca_pem = std::fs::read(&cert_path)?;
let tls = ClientTlsConfig::new()
    .with_root_certificates_provider(StaticProvider::new(RootCertificates::from_pem(ca_pem)));
let creds: Arc<dyn ChannelCredentials> = Arc::new(RustlsChannelCredentials::new(tls)?);

let channel = Channel::builder(
    format!("dns:///{host}:{port}"),
    creds,
    grpc_tokio::runtime(),
)
.build();
```

`with_root_certificates_provider` is generic over `Provider<RootCertificates>`, and `Provider` is
sealed behind a private `SealedToken` with `StaticProvider` as the only implementation in the crate, so
the `StaticProvider::new` wrapper is required rather than passing a `RootCertificates` directly. The
same holds for `ServerTlsConfig::new`, which takes a `Provider<IdentityList>`. The ported publisher does
exactly this in `channel_credentials_from_pem`, and `build_channel` takes the resulting
`Arc<dyn ChannelCredentials>`.

Points worth knowing:

- **Target syntax.** The scheme's authority section names a name-resolution server, not your
  endpoint, so the loopback form is `dns:///127.0.0.1:3777` with three slashes. `dns://host:port`
  with two is read as "resolve via that nameserver" and leaves an empty path. An IPv6 address needs
  its brackets percent-encoded, as in `dns:///%5B::1%5D:50051`. `Channel::builder` panics rather
  than returning an error on a target it cannot parse, which is a known upstream gap.
- **Omitting the roots changes the trust anchor.** `ClientTlsConfig::new()` with no
  `with_root_certificates_provider` falls through to rustls' `with_platform_verifier()`, which uses the
  system root store. For this project the publisher must set the provider explicitly, because the test
  certificate is not in any system store.
- **Verification name.** TLS server-name verification is driven by the channel's authority, which
  defaults to the host from the target string, which is `BATTLE_HOST`. That is why the SAN has to
  match `BATTLE_HOST`. `ChannelBuilder::authority(..)` is the lever when the certificate name and
  the connect address legitimately differ. Note that `authority` is also used as the HTTP/2
  `:authority`, so overriding it changes both.
- **No IP limitation.** Older rustls guidance about refusing IP addresses in `ServerName` no longer
  applies. The pki-types version in this tree parses an IPv4 or IPv6 literal into
  `ServerName::IpAddress`, so connecting to `BATTLE_HOST=127.0.0.1` against a certificate with
  `IP:127.0.0.1` verifies.
- **Protocol floor.** `grpc-rustls` clamps versions and suites separately. Both configs call
  `rustls::ConfigBuilder::with_protocol_versions(&[&TLS13, &TLS12])`, so TLS 1.0 and 1.1 are excluded
  by that call on each side. Independently, `sanitize_crypto_provider` filters the installed provider's
  suites, keeping every TLS 1.3 suite and exactly six TLS 1.2 suites, all ECDHE with AEAD: AES-128-GCM
  and AES-256-GCM for both ECDSA and RSA, plus ChaCha20-Poly1305 for both. It errors out with
  `Crypto provider has no cipher suites matching the security policy (TLS1.3 or TLS1.2+ECDHE)` if
  nothing survives. Static-RSA key exchange is not in the kept set, so it is never offered.
- **ALPN.** Both sides require `h2`. The server advertises it and the client refuses a connection
  that did not negotiate it, which is why a plain HTTPS server on the same port looks like a
  handshake failure to the publisher.
- **Session resumption is disabled on both sides.** The client sets `Resumption::disabled()` and the
  server installs a `NoTicketer` that refuses to issue tickets, so no session ticket or pre-shared-key
  resumption happens. Each connection does a full handshake.
- **mTLS is available but unused.** The server is configured without client authentication. To
  require it, `ServerTlsConfig::with_request_type` takes
  `TlsClientCertificateRequestType::RequireAndVerify { roots_provider }` (or `RequestAndVerify`),
  and the client supplies its own `Identity` through
  `ClientTlsConfig::with_identity_provider`.

## Server identity configuration

```rust
use std::sync::Arc;

use grpc_rustls::Identity;
use grpc_rustls::StaticProvider;
use grpc_rustls::server::RustlsServerCredentials;
use grpc_rustls::server::ServerTlsConfig;

let _ = rustls::crypto::ring::default_provider().install_default();

let cert = std::fs::read(&cert_path)?;
let key = std::fs::read(&key_path)?;
let identity = Identity::from_pem(cert, key);

// ServerTlsConfig::new takes a Provider<IdentityList>, hence the Vec inside StaticProvider.
let tls = ServerTlsConfig::new(StaticProvider::new(vec![identity]));
let creds = Arc::new(RustlsServerCredentials::new(tls)?);
```

`Identity::from_pem` wants the leaf first if the PEM holds a chain. `ServerTlsConfig::new` takes any
provider of `IdentityList`, so multiple identities (for example an RSA and an ECDSA leaf on the same
port) go in the one vector. A vector with no entries is rejected with "need at least one server
identity". An empty or unreadable path is an error from `std::fs::read` before the credentials
constructor ever runs, so a missing `BATTLE_TLS_CERT` file fails at startup rather than on the
first connection.

`Provider` is a sealed trait in this crate, which is why the `StaticProvider` wrapper is required
even for a value that never changes. The `StaticIdentityProvider` and
`StaticRootCertificatesProvider` aliases name exactly those two uses.

The snippet above is the shape used by `interop/src/bin/server.rs` in the pinned tree, which is the
upstream reference for a TLS server on this stack. That binary picks `aws_lc_rs`; this project
installs `ring` instead for riscv64, which is the only difference.

## A CA plus leaf, closer to real deployment

If you want the publisher to trust a CA rather than the leaf itself, which is what a deployed
`fullchain.pem` implies, issue through a throwaway CA:

```sh
cd "$HOME/.local/share/battle-tls-local"

# 1. Throwaway CA
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 7 \
  -keyout ca.key -out ca.pem -subj "/CN=battle-test-ca" \
  -addext "basicConstraints=critical,CA:TRUE" \
  -addext "keyUsage=critical,keyCertSign,cRLSign"

# 2. Server key and request
openssl ecparam -genkey -name prime256v1 -noout -out private.key
chmod 600 private.key
openssl req -new -key private.key -out server.csr -subj "/CN=titan.local"

# 3. Sign it with the CA, putting the names in the SAN
openssl x509 -req -in server.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 1 \
  -extfile <(printf "subjectAltName=DNS:titan.local,IP:127.0.0.1\nextendedKeyUsage=serverAuth\n") \
  -out leaf.crt

# 4. Chain for the server: leaf first, then the CA
cat leaf.crt ca.pem > fullchain.pem

rm -f server.csr leaf.crt ca.srl
```

Then:

```sh
BATTLE_TLS_CERT="$PWD/fullchain.pem" BATTLE_TLS_KEY="$PWD/private.key" ./target/release/battle_server
BATTLE_TLS_CERT="$PWD/ca.pem" BATTLE_HOST=titan.local ./target/release/battle_publisher
```

The publisher's `BATTLE_TLS_CERT` is now the CA only, and the server's is the leaf plus the CA. The
`extendedKeyUsage=serverAuth` line matters: webpki checks purposes, and a bare CA-signed leaf
without it can be rejected for server authentication.

## Debugging a handshake

Order matters. Check the cheap things first:

```sh
# Does the file parse, and does the SAN contain what BATTLE_HOST says?
openssl x509 -in fullchain.pem -noout -subject -issuer -dates -ext subjectAltName

# Do the leaf and key go together? Compare the two public-key digests.
openssl x509 -in fullchain.pem -noout -pubkey | openssl sha256
openssl pkey -in private.key -pubout | openssl sha256

# Is something else on the port, and does it offer h2?
openssl s_client -connect 127.0.0.1:3777 -alpn h2 -CAfile fullchain.pem </dev/null
```

`s_client` with `-alpn h2` against a working server completes and prints the negotiated protocol.
`No ALPN negotiated` means the listener is not this server. A verification error there names the
reason: expired, self-signed (the trust store is not the right one), or a hostname mismatch, which
is the SAN problem described above.

Symptoms on the publisher side and what they mean:

| Message | Cause |
|---|---|
| `No crypto provider installed...` | The rustls provider was never installed, or the provider feature is off in the manifest. |
| `need at least one server identity` | The server's identity vector was empty, usually an unreadable or wrong-format cert file. |
| `Server did not negotiate ALPN (h2 required)` | Something without h2 answered, or the server side is not grpc-rust. |
| Certificate verification failure | `BATTLE_TLS_CERT` is not the issuer of what the server presented, or the SAN does not match `BATTLE_HOST`. |
| Handshake failure, no ack, no server output | Wrong port, or a TLS version or cipher the other end does not offer. |

The publisher's `Connected to https://{host}:{port}` line is not evidence of a handshake. The channel
is lazy and `Channel::builder(..).build()` cannot fail, so that line prints before any TCP connection
exists. The first real I/O is the `stream_elements()` await, and a TLS failure surfaces there as a
non-Ok stream status, which the drain task reports on standard error as `stream ended: ...` rather than
failing the connect step.

If you must see the wire, both `ClientTlsConfig` and `ServerTlsConfig` have
`insecure_with_key_log_path`. It writes TLS session keys to a file for Wireshark. It is named
`insecure` because that file decrypts past traffic: use it in a throwaway directory, with the key
file, and delete both. Never point it at anything inside a repository.

## Deployment checklist

- Absolute paths in `BATTLE_TLS_CERT`, `BATTLE_TLS_KEY`, and the publisher's trust file.
- The key readable by the service user only, mode 0600, and never group-writable.
- SAN contains every name or address clients use. Add all of them to one certificate rather than
  shipping one per name, unless you want several entries in the server's identity vector.
- A real CA-issued chain for anything beyond a test. A self-signed leaf handed to the publisher as
  its own trust anchor works but is not a deployment.
- No PEM, key, or certificate file committed. `git status --ignored` should show the TLS files as
  ignored, and a certificate-renewal script should not print its key to a log.
- A one-day test certificate expires. If a previously working loopback run starts failing
  verification, check the dates before debugging anything else.
