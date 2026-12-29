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
    assert_eq!(session.user.name, "Anna");
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/v1/auth/verify");
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["token"], "one-time");
}

#[tokio::test]
async fn auth_me_includes_profile_image_fields() {
    let (base, rx) = mock_server(json!({
        "id": "u1",
        "name": "Anna",
        "phone": null,
        "email": "anna@example.com",
        "hasProfileImage": true,
        "profileImageUrl": "https://cdn.example/avatar.png"
    }));
    let me = client(&base).auth().me().await.unwrap();
    assert_eq!(me.name, "Anna");
    assert_eq!(me.email.as_deref(), Some("anna@example.com"));
    assert!(me.has_profile_image);
    assert_eq!(
        me.profile_image_url.as_deref(),
        Some("https://cdn.example/avatar.png")
    );
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/v1/auth/me");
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

#[tokio::test]
async fn teams_list_and_access_are_typed() {
    let (base, rx) = mock_server(json!({
        "data": [{
            "slug": "demo",
            "name": "Demo Team",
            "logo": "https://cdn.example/logo.png",
            "permissions": ["team-view"],
            "access": {"nativeApps": {"staff": true, "scan": false}},
            "accessCatalog": {"nativeApps": ["staff", "scan"]},
            "place": {"slug": "hq", "name": {"en": "Headquarters"}, "city": "Wien"}
        }]
    }));
    let teams = client(&base).teams().list().await.unwrap();
    assert_eq!(teams.len(), 1);
    let team = &teams[0];
    assert_eq!(team.slug, "demo");
    assert!(team.has_permission("team-view"));
    assert!(team.can_access_native_app("staff"));
    assert!(!team.can_access_native_app("scan"));
    assert_eq!(team.place.as_ref().unwrap().slug, "hq");
    assert_eq!(
        team.access_catalog.as_ref().unwrap().native_apps.as_deref(),
        Some(&["staff".to_string(), "scan".to_string()][..])
    );
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/v1/teams");
}

#[tokio::test]
async fn staff_self_service_responses_are_typed() {
    let (base, _rx) = mock_server(json!({
        "data": {
            "date": "2026-12-26",
            "team": {"slug": "demo", "name": "Demo Team"},
            "clockState": "clocked_out",
            "pendingAbsences": [],
            "pendingCorrections": [],
            "settings": {"annualVacationDays": 25, "workdays": [1,2,3,4,5], "holidays": []}
        }
    }));
    let today = client(&base).staff().me_today(None).await.unwrap();
    assert_eq!(today.team.slug, "demo");
    assert_eq!(today.clock_state, "clocked_out");
    assert_eq!(today.settings.annual_vacation_days, 25.0);

    let (base, _rx) = mock_server(json!({
        "data": [{
            "id": "shift-1",
            "userId": "u1",
            "startsAt": "2026-12-26T09:00:00+00:00",
            "endsAt": "2026-12-26T17:00:00+00:00",
            "status": "scheduled"
        }]
    }));
    let shifts = client(&base).staff().me_shifts(None, None).await.unwrap();
    assert_eq!(shifts[0].id, "shift-1");
    assert_eq!(shifts[0].status, "scheduled");
}

#[tokio::test]
async fn generated_resources_return_typed_models() {
    let (base, _rx) = mock_server(json!({
        "data": [{
            "id": "place-1",
            "slug": "hq",
            "name": {"en": "Headquarters"},
            "lat": 48.2,
            "lng": 16.3
        }]
    }));
    let places = client(&base)
        .places()
        .list(Some(json!({"team": "demo"})))
        .await
        .unwrap();
    assert_eq!(places[0].slug, "hq");

    let (base, _rx) = mock_server(json!({"data": {"slug": "p1", "name": {"en": "Product"}}}));
    let product = client(&base).products().get(json!("p1")).await.unwrap();
    assert_eq!(product.slug, "p1");
}

#[tokio::test]
async fn void_endpoints_tolerate_empty_data_payload() {
    let (base, _rx) = mock_server(json!({"data": []}));
    client(&base)
        .contacts()
        .delete(json!("contact-1"))
        .await
        .unwrap();
}

#[tokio::test]
async fn payment_milestone_sdk_methods_match_api_contract() {
    let (base, rx) = mock_server(json!({
        "id": "quote-1",
        "type": "quote",
        "status": "pending",
        "total": 648000,
        "paymentMilestones": [{
            "id": "m1",
            "label": "Anzahlung",
            "percentageBasisPoints": 3000,
            "trigger": "on_acceptance",
            "triggerOffsetDays": null,
            "dueDays": 14,
            "netCents": 162000,
            "taxCents": 32400,
            "grossCents": 194400,
            "taxBreakdown": [{"rate": 20, "name": "Normalsatz", "net": 162000, "tax": 32400}],
            "status": "triggered",
            "triggeredAt": "2026-12-29T10:00:00Z",
            "paidAt": null,
            "paymentOrder": {
                "id": "pay-1",
                "status": "pending",
                "total": 194400,
                "paymentUrl": "https://pay.example/pay-1"
            }
        }]
    }));
    let order = client(&base)
        .orders()
        .trigger_payment_milestone(json!("quote-1"), json!("m1"))
        .await
        .unwrap();
    assert_eq!(order.id, "quote-1");
    let milestones = order.payment_milestones.unwrap();
    assert_eq!(milestones.len(), 1);
    assert_eq!(milestones[0].label, "Anzahlung");
    assert_eq!(milestones[0].gross_cents, 194400.0);
    assert_eq!(milestones[0].status, "triggered");
    assert_eq!(
        milestones[0]
            .payment_order
            .as_ref()
            .and_then(|payment_order| payment_order.payment_url.as_deref()),
        Some("https://pay.example/pay-1")
    );
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/v1/orders/quote-1/payment-milestones/m1/trigger");
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body, json!({}));

    let (base, rx) = mock_server(json!({
        "id": "quote-1",
        "type": "quote",
        "status": "pending",
        "total": 648000,
        "paymentMilestones": [{
            "id": "m1",
            "label": "Start",
            "percentageBasisPoints": 3000,
            "trigger": "on_acceptance",
            "triggerOffsetDays": null,
            "dueDays": 7,
            "netCents": 162000,
            "taxCents": 32400,
            "grossCents": 194400,
            "taxBreakdown": [],
            "status": "triggered",
            "triggeredAt": "2026-12-29T10:00:00Z",
            "paidAt": null,
            "paymentOrder": null
        }]
    }));
    let order = client(&base)
        .orders()
        .update_payment_schedule(
            json!("quote-1"),
            json!([
                {"label": "Start", "percentageBasisPoints": 3000, "trigger": "on_acceptance", "dueDays": 7},
                {"label": "Rest", "percentageBasisPoints": 7000, "trigger": "manual", "dueDays": 7}
            ]),
        )
        .await
        .unwrap();
    assert_eq!(order.payment_milestones.unwrap()[0].label, "Start");
    let req = rx.recv().unwrap();
    assert_eq!(req.method, "PUT");
    assert_eq!(req.path, "/v1/orders/quote-1/payment-milestones");
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["paymentMilestones"][0]["label"], "Start");
    assert_eq!(body["paymentMilestones"][1]["percentageBasisPoints"], 7000);

    let (base, rx) = mock_server(json!({
        "id": "proposal-1",
        "slug": "website",
        "title": "Website",
        "status": "sent",
        "priceMode": "gross",
        "paymentMilestones": [{
            "id": "m1",
            "label": "Anzahlung",
            "percentageBasisPoints": 3000,
            "trigger": "on_acceptance",
            "triggerOffsetDays": null,
            "dueDays": 14
        }]
    }));
    let proposal = client(&base)
        .proposals()
        .create(json!({
            "contactId": "contact-1",
            "title": "Website",
            "items": [],
            "paymentMilestones": [{
                "label": "Anzahlung",
                "percentageBasisPoints": 3000,
                "trigger": "on_acceptance",
                "dueDays": 14
            }]
        }))
        .await
        .unwrap();
    assert_eq!(proposal.payment_milestones.unwrap()[0].label, "Anzahlung");
    let req = rx.recv().unwrap();
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["paymentMilestones"][0]["percentageBasisPoints"], 3000);

    let (base, rx) = mock_server(json!({
        "id": "proposal-1",
        "slug": "website",
        "title": "Renamed",
        "status": "sent",
        "priceMode": "gross"
    }));
    let proposal = client(&base)
        .proposals()
        .update(
            json!("proposal-1"),
            json!({
                "title": "Renamed",
                "paymentMilestones": [{
                    "label": "Restzahlung",
                    "percentageBasisPoints": 10000,
                    "trigger": "manual"
                }]
            }),
        )
        .await
        .unwrap();
    assert_eq!(proposal.title, "Renamed");
    let req = rx.recv().unwrap();
    let body: Value = serde_json::from_str(&req.body).unwrap();
    assert_eq!(body["paymentMilestones"][0]["label"], "Restzahlung");
    assert!(body.get("password").is_none());
}

#[test]
fn discriminated_unions_deserialize_by_tag() {
    use joai_sdk::types::{ChallengeEvaluation, StoreItem};

    let item: StoreItem = serde_json::from_value(json!({
        "type": "agent",
        "item": {"uuid": "agent-1", "name": "Ada"}
    }))
    .unwrap();
    assert!(matches!(item, StoreItem::Agent { .. }));

    let eval: ChallengeEvaluation = serde_json::from_value(json!({
        "policy": "code",
        "answers": ["42"],
        "maxAttempts": 3
    }))
    .unwrap();
    match eval {
        ChallengeEvaluation::Code {
            answers,
            max_attempts,
        } => {
            assert_eq!(answers, vec!["42"]);
            assert_eq!(max_attempts, Some(3.0));
        }
        other => panic!("unexpected variant: {other:?}"),
    }
}

#[tokio::test]
async fn null_required_fields_fall_back_to_defaults() {
    let (base, _rx) = mock_server(json!({"data": {"id": "u1", "name": null, "email": null}}));
    let user = client(&base).auth().me().await.unwrap();
    assert_eq!(user.id, "u1");
    assert_eq!(user.name, "");
    assert_eq!(user.email, None);
}
