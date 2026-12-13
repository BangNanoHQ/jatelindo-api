//! Against a server on this machine only: what the client writes to its
//! output, and how long it waits for a server that never answers.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use jatelindo_api::{Credentials, InquiryRequest, JatelindoClient, SingleTransferRequest, TransactionStatusRequest};

const SECRET: &str = "a-test-secret";
const TOKEN: &str = "a-test-token";

fn client() -> JatelindoClient {
    JatelindoClient::new(Credentials::new("a-test-key".into(), "a-test-user".into(), "a-test-password".into(), SECRET.into())).unwrap()
}

/// A server that takes every request and answers with `body`, or never.
fn server(body: Option<&'static str>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut held = vec![];
        for mut s in listener.incoming().flatten() {
            let Some(body) = body else {
                held.push(s);
                continue;
            };
            let _ = s.read(&mut [0; 8192]);
            let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    at
}

/// Every kind of call, one after the other.
async fn every_call() {
    let c = client();
    println!("{c:?}");
    let _ = c.login().await;
    let _ = c.balance_inquiry(TOKEN).await;
    let _ = c.inquiry(TOKEN, InquiryRequest::new("123".into(), 10_000, 4, "08".into(), "SITI".into())).await;
    let _ = c.single_transfer(TOKEN, SingleTransferRequest::new("123".into(), "1".into(), 10_000, 4, "08".into(), "SITI".into())).await;
    let _ = c.transaction_status(TOKEN, TransactionStatusRequest::new("1".into())).await;
}

// Run by the test below in a process of its own, to read all it writes.
#[tokio::test]
#[ignore]
async fn talker() {
    every_call().await;
}

#[test]
fn nothing_secret_is_written_out() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["talker", "--exact", "--ignored", "--nocapture"])
        .env("JATELINDO_URL", server(Some(r#"{"status":{"responseCode":"A00","message":"PROCESSED","description":"-"}}"#)))
        .env("JATELINDO_ENV", "development")
        .output()
        .unwrap();
    assert!(out.status.success());
    let wrote = String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    let hashed = Credentials::new("".into(), "".into(), "".into(), SECRET.into()).hashed_secret();
    for secret in [SECRET, &hashed, TOKEN, "a-test-key", "a-test-password", "RequestAuth"] {
        // not printed here either
        assert!(!wrote.contains(secret), "the client wrote a secret, or what it is signed with, to its output");
    }
}

#[test]
fn no_call_waits_for_ever() {
    unsafe {
        std::env::set_var("JATELINDO_URL", server(None));
        std::env::set_var("JATELINDO_ENV", "development");
        std::env::set_var("JATELINDO_TIMEOUT_SECONDS", "1");
    }
    let (over, waited) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let start = Instant::now();
        tokio::runtime::Runtime::new().unwrap().block_on(every_call());
        let _ = over.send(start.elapsed());
    });
    let took = waited.recv_timeout(Duration::from_secs(20)).expect("a call was still waiting after 20 seconds");
    assert!(took < Duration::from_secs(10), "{took:?}");
}
