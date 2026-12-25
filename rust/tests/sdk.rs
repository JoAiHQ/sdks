use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use joai_sdk::{JoAiClient, JoAiClientConfig};
use serde_json::{Value, json};

struct Captured {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn mock_server(response: Value) -> (String, mpsc::Receiver<Captured>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let read = stream.read(&mut chunk).unwrap_or(0);
            if read == 0 {
                break;
            }
            buffer.extend_from_slice(&chunk[..read]);
            if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                let header_end = buffer.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                let headers_text = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                let content_length = headers_text
                    .lines()
                    .find_map(|line| {
                        let lower = line.to_lowercase();
                        lower
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                    })
                    .unwrap_or(0);
                while buffer.len() < header_end + content_length {
                    let read = stream.read(&mut chunk).unwrap_or(0);
                    if read == 0 {
                        break;
                    }
                    buffer.extend_from_slice(&chunk[..read]);
                }
                let headers_text = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                let mut lines = headers_text.lines();
                let request_line = lines.next().unwrap_or("");
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();
                let headers = lines
                    .filter_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        Some((k.trim().to_lowercase(), v.trim().to_string()))
                    })
                    .collect();
                let body =
                    String::from_utf8_lossy(&buffer[header_end..header_end + content_length])
                        .to_string();
                let _ = tx.send(Captured {
                    method,
                    path,
                    headers,
                    body,
                });
                break;
            }
        }
        let payload = response.to_string();
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let _ = stream.write_all(reply.as_bytes());
    });
    (format!("http://{addr}"), rx)
}

fn client(base: &str) -> JoAiClient {
    JoAiClient::new(JoAiClientConfig {
        api_token: Some("bearer-token".into()),
        team: Some("demo".into()),
        base_url_override: Some(base.into()),
        ..Default::default()
    })
    .unwrap()
}

#[tokio::test]
async fn auth_native_session_matches_ts_contract() {
    let (base, rx) = mock_server(json!({"token":"session","user":{"id":"u1","name":"Anna"}}));
    let session = client(&base)
        .auth()
        .exchange_native_session("one-time")
        .await
        .unwrap();
    assert_eq!(session.token, "session");
    assert_eq!(session.user.name.as_deref(), Some("Anna"));
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/v1/auth/verify");
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["token"], "one-time");
}

#[tokio::test]
async fn teams_and_staff_requests_match_api_contract() {
    let (base, rx) = mock_server(json!({"slug":"demo","meta":{"settings":{"apps":["staff"]}}}));
    let c = client(&base);
    c.teams()
        .update_setting("demo", "apps", json!(["staff"]))
        .await
        .unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "PUT");
    assert_eq!(req.path, "/v1/teams/demo/settings/apps");
    assert_eq!(
        req.headers
            .iter()
            .find(|(k, _)| k == "x-team")
            .map(|(_, v)| v.as_str()),
        Some("demo")
    );
    assert_eq!(
        req.headers
            .iter()
            .find(|(k, _)| k == "authorization")
            .map(|(_, v)| v.as_str()),
        Some("Bearer bearer-token")
    );
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["value"], json!(["staff"]));

    let (base, rx) = mock_server(
        json!({"id":"shift-1","userId":"u1","startsAt":"2026-12-25T09:00:00+00:00","endsAt":"2026-12-25T17:00:00+00:00","status":"scheduled"}),
    );
    let c = client(&base);
    let shift = c
        .staff()
        .create_shift(
            "demo",
            json!({
                "userId":"u1",
                "startsAt":"2026-12-25T09:00:00+00:00",
                "endsAt":"2026-12-25T17:00:00+00:00"
            }),
        )
        .await
        .unwrap();
    assert_eq!(shift.id, "shift-1");
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/v1/teams/demo/staff/shifts");
}

#[tokio::test]
async fn parity_methods_build_real_requests() {
    let (base, rx) = mock_server(json!([]));
    let c = client(&base);
    c.tags().list(Some(json!("contact"))).await.unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/v1/tags?type=contact");

    let (base, rx) = mock_server(json!({"id":"c1","name":"Anna"}));
    let c = client(&base);
    c.contacts().create(json!({"name":"Anna"})).await.unwrap();
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/v1/contacts");
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["name"], "Anna");
    assert!(body.get("wallets").is_none());
}

#[tokio::test]
async fn download_asset_fetches_bytes_from_absolute_url() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let body = vec![137, 80, 78, 71];
    let body_reply = body.clone();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let reply = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body_reply.len()
        );
        let _ = stream.write_all(reply.as_bytes());
        let _ = stream.write_all(&body_reply);
    });
    let c = JoAiClient::new(JoAiClientConfig::default()).unwrap();
    let bytes = c
        .download_asset(&format!("http://{addr}/logo.png"), 16)
        .await
        .unwrap();
    assert_eq!(bytes, body);
}
