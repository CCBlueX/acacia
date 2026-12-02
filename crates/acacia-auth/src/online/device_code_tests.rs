use std::io::{Read, Write};
use std::net::TcpListener;

use super::config::{AuthConfig, Endpoints};
use super::{AuthClient, DeviceCodePoll, DeviceCodePrompt};
use crate::Error;
use crate::jwt::now_unix;

fn serve(responses: Vec<(u16, &'static str)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/token", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for (status, body) in responses {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let read = stream.read(&mut chunk).unwrap();
                request.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&request).to_lowercase();
                let Some(head) = text.find("\r\n\r\n") else { continue };
                let length = text
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length: "))
                    .map_or(0, |value| value.trim().parse::<usize>().unwrap());
                if request.len() >= head + 4 + length {
                    break;
                }
            }
            let response = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\nlocation: /token\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
        }
    });
    url
}

fn prompt(expires_in: u64) -> DeviceCodePrompt {
    DeviceCodePrompt {
        user_code: "ABCD1234".into(),
        verification_uri: "https://www.microsoft.com/link".into(),
        expires_in,
        interval: 5,
        device_code: "device".into(),
        issued_at: now_unix(),
    }
}

#[tokio::test]
async fn one_poll_per_call_against_the_configured_endpoint() {
    let live_token = serve(vec![
        (400, r#"{"error":"authorization_pending","error_description":"pending"}"#),
        (400, r#"{"error":"slow_down"}"#),
        (200, r#"{"token_type":"bearer","expires_in":86400,"access_token":"access","refresh_token":"refresh","user_id":"user"}"#),
        (400, r#"{"error":"authorization_declined"}"#),
    ]);
    let endpoints = Endpoints { live_token, ..Endpoints::default() };
    let client = AuthClient::new(AuthConfig { endpoints, ..AuthConfig::default() }).unwrap();
    let prompt = prompt(900);

    assert_eq!(client.check_device_code(&prompt).await.unwrap(), DeviceCodePoll::Pending);
    assert_eq!(client.check_device_code(&prompt).await.unwrap(), DeviceCodePoll::SlowDown);
    let DeviceCodePoll::Token(token) = client.check_device_code(&prompt).await.unwrap() else {
        panic!("the third poll signs in");
    };
    assert_eq!(token.access_token, "access");
    assert_eq!(token.refresh_token.as_deref(), Some("refresh"));
    assert!(matches!(client.check_device_code(&prompt).await, Err(Error::DeviceCodeDeclined)));
}

#[tokio::test]
async fn an_expired_code_is_not_polled() {
    let client = AuthClient::new(AuthConfig::default()).unwrap();
    let mut prompt = prompt(900);
    prompt.issued_at -= 901;
    assert!(matches!(client.check_device_code(&prompt).await, Err(Error::DeviceCodeExpired)));
}

#[tokio::test]
async fn a_redirect_is_an_error_and_is_not_followed() {
    let live_token = serve(vec![
        (307, "{}"),
        (200, r#"{"token_type":"bearer","expires_in":86400,"access_token":"access"}"#),
    ]);
    let endpoints = Endpoints { live_token: live_token.clone(), ..Endpoints::default() };
    let client = AuthClient::new(AuthConfig { endpoints, ..AuthConfig::default() }).unwrap();
    match client.check_device_code(&prompt(900)).await {
        Err(Error::Status { endpoint, status: 307, .. }) => assert_eq!(endpoint, live_token),
        other => panic!("{other:?}"),
    }
}

#[test]
fn default_endpoints_are_the_real_services() {
    let endpoints = Endpoints::default();
    assert_eq!(endpoints.live_token, "https://login.live.com/oauth20_token.srf");
    assert_eq!(endpoints.java_profile, "https://api.minecraftservices.com/minecraft/profile");
    assert_eq!(endpoints.playfab, None);
}

#[tokio::test]
async fn failed_bodies_keep_no_token_and_are_read_up_to_one_mib() {
    static HUGE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| "x".repeat((1 << 20) + 1));
    let live_token = serve(vec![(500, r#"{"access_token":"secret-token"}"#), (500, HUGE.as_str())]);
    let endpoints = Endpoints { live_token, ..Endpoints::default() };
    let client = AuthClient::new(AuthConfig { endpoints, ..AuthConfig::default() }).unwrap();
    let error = client.check_device_code(&prompt(900)).await.unwrap_err();
    assert!(matches!(&error, Error::Status { status: 500, body, .. } if body == "fields access_token"), "{error:?}");
    assert!(!format!("{error:?} {error}").contains("secret-token"));
    match client.check_device_code(&prompt(900)).await {
        Err(Error::Protocol { reason, .. }) => assert_eq!(reason, "response larger than 1 MiB"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn tokens_do_not_show_in_debug() {
    let token = super::MsaToken {
        access_token: "secret-access".into(),
        refresh_token: Some("secret-refresh".into()),
        expires_at: 1,
        user_id: None,
    };
    let mut tokens = super::CachedTokens::new(Some(token));
    tokens.client_key = Some("secret-key".into());
    let shown = format!("{tokens:?} {:?}", prompt(900));
    for secret in ["secret", &tokens.xbox_device_key, "device\""] {
        assert!(!shown.contains(secret), "{shown}");
    }
}
