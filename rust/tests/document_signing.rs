use joai_sdk::{JoAiClient, JoAiClientConfig};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

struct Captured {
    method: String,
    path: String,
    body: Option<Value>,
}

fn mock_server(expected: usize) -> (String, mpsc::Receiver<Captured>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for _ in 0..expected {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buffer = Vec::new();
            let mut chunk = [0u8; 8192];
            loop {
                let read = match stream.read(&mut chunk) {
                    Ok(n) if n > 0 => n,
                    _ => break,
                };
                buffer.extend_from_slice(&chunk[..read]);
                if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                    let header_end = buffer.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                    let headers = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            line.to_lowercase()
                                .strip_prefix("content-length:")
                                .and_then(|v| v.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    while buffer.len() < header_end + length {
                        let read = match stream.read(&mut chunk) {
                            Ok(n) if n > 0 => n,
                            _ => break,
                        };
                        buffer.extend_from_slice(&chunk[..read]);
                    }
                    let text = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                    let mut lines = text.lines();
                    let request_line = lines.next().unwrap_or("");
                    let mut parts = request_line.split_whitespace();
                    let method = parts.next().unwrap_or("").to_string();
                    let path = parts.next().unwrap_or("").to_string();
                    let body_text =
                        String::from_utf8_lossy(&buffer[header_end..header_end + length])
                            .to_string();
                    let body = if body_text.trim().is_empty() {
                        None
                    } else {
                        Some(serde_json::from_str(&body_text).unwrap_or(Value::String(body_text)))
                    };
                    let _ = tx.send(Captured { method, path, body });
                    break;
                }
            }
            let payload = "{\"data\":null}";
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                payload.len(),
                payload
            );
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (format!("http://{addr}"), rx)
}

fn client(base: &str) -> JoAiClient {
    JoAiClient::new(JoAiClientConfig {
        api_token: Some("token".into()),
        team: Some("demo".into()),
        base_url_override: Some(base.into()),
        ..Default::default()
    })
    .unwrap()
}

#[tokio::test]
async fn signing_workflow_matches_ts_contract() {
    let (base, rx) = mock_server(9);
    let client = client(&base);
    let documents = client.documents();

    documents.get_signing(json!("doc_1")).await.unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/v1/documents/doc_1/signing");

    documents
        .attach_signing_source(json!("doc_1"), json!("media_1"))
        .await
        .unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.path, "/v1/documents/doc_1/signing/source");
    assert_eq!(req.body, Some(json!({ "mediaId": "media_1" })));

    documents
        .add_signer(
            json!("doc_1"),
            json!({ "name": "Anna", "email": "anna@example.test" }),
        )
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/doc_1/signing/signers"
    );

    documents
        .send_for_signing(json!("doc_1"), None)
        .await
        .unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.path, "/v1/documents/doc_1/signing/send");
    assert_eq!(req.body, Some(json!({})));

    documents
        .sign_internal(
            json!("doc_1"),
            json!("signer_0"),
            json!({ "typedSignature": "Maria", "consent": true }),
        )
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/doc_1/signing/signers/signer_0/sign"
    );

    documents
        .create_wallet_challenge(
            json!("doc_1"),
            json!("signer_0"),
            json!({ "chain": "ethereum", "address": "0xabc" }),
        )
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/doc_1/signing/signers/signer_0/wallet/challenge"
    );

    documents
        .rotate_signer_link(json!("doc_1"), json!("signer_1"))
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/doc_1/signing/signers/signer_1/link"
    );

    documents.void_signing(json!("doc_1")).await.unwrap();
    assert_eq!(rx.recv().unwrap().path, "/v1/documents/doc_1/signing/void");
}

#[tokio::test]
async fn public_signing_matches_ts_contract() {
    let (base, rx) = mock_server(5);
    let client = client(&base);
    let documents = client.documents();

    documents
        .get_signing_state(json!("token/a b"))
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/signing/token%2Fa%20b"
    );

    documents
        .request_signing_otp(json!("token/a b"))
        .await
        .unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.path, "/v1/documents/signing/token%2Fa%20b/otp");
    assert_eq!(req.body, Some(json!({})));

    documents
        .request_public_wallet_challenge(
            json!("token/a b"),
            json!({ "chain": "solana", "address": "abc" }),
        )
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/signing/token%2Fa%20b/wallet/challenge"
    );

    documents
        .sign_public(
            json!("token/a b"),
            json!({ "otp": "123456", "consent": true }),
        )
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/signing/token%2Fa%20b/sign"
    );

    documents
        .get_signer(json!("doc_1"), json!("signer_1"))
        .await
        .unwrap();
    assert_eq!(
        rx.recv().unwrap().path,
        "/v1/documents/doc_1/signing/signers/signer_1"
    );
}

#[test]
fn public_signing_state_deserializes_typed() {
    let state: joai_sdk::types::PublicDocumentSigningState = serde_json::from_value(json!({
        "document": {
            "name": "Vereinsvertrag 2026",
            "signingStatus": "partially_signed",
            "sourceSha256": "abc",
            "teamName": "Sportverein Hollabrunn"
        },
        "signer": {
            "id": "s1",
            "name": "Anna Unterschrift",
            "email": "anna@example.test",
            "title": "Schriftführerin",
            "role": "external",
            "status": "pending",
            "otpRequired": true
        },
        "signers": [{"name": "Maria Muster", "title": "Obfrau", "role": "internal", "status": "signed"}],
        "previewUrl": "https://api.example/signing/token/file?expires=1&signature=x",
        "sealedAvailable": false
    }))
    .unwrap();

    assert_eq!(state.document.signing_status, "partially_signed");
    assert_eq!(state.signer.name, "Anna Unterschrift");
    assert!(state.signer.otp_required);
    assert_eq!(state.signers[0].status, "signed");
    assert!(state.document.source_sha256.is_some());
    assert!(!state.sealed_available);
}
