//! A provider on this machine is reached directly, never through a proxy.
//!
//! Plain `http` is accepted only for a loopback host (ADR-100), because that
//! traffic never leaves the machine. A proxy breaks that: with `HTTP_PROXY`
//! set, or a system proxy on macOS or Windows, reqwest 0.13 sends a request
//! for `http://127.0.0.1:11434` to the proxy, in the clear, notes included.
//! It has no exception for loopback of its own; the macOS reader does not even
//! look at the system's bypass list.
//!
//! This is its own test binary because it sets proxy variables for the whole
//! process, which would reach any test running beside it.

mod common;

use common::{serve, Canned};
use notes_ai::{OpenAiProvider, Provider};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::mpsc,
    thread,
    time::Duration,
};

/// A proxy that answers every request with 502 and reports its request line.
fn proxy() -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = vec![];
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && stream.read_exact(&mut byte).is_ok() {
                head.push(byte[0]);
            }
            let line = String::from_utf8_lossy(&head)
                .lines()
                .next()
                .unwrap_or("")
                .to_owned();
            let _ = tx.send(line);
            let _ = stream.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });
    (address, rx)
}

#[test]
fn a_provider_on_this_machine_is_reached_directly_even_with_a_proxy_configured() {
    let (proxy, seen_by_proxy) = proxy();
    for name in [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        std::env::set_var(name, &proxy);
    }
    std::env::remove_var("NO_PROXY");
    std::env::remove_var("no_proxy");

    let body = r#"{"object":"list","data":[{"id":"llama3.1","object":"model"}]}"#;
    for host in ["127.0.0.1", "localhost"] {
        let (base, server) = serve(vec![Canned::json(200, body)]);
        let base = base.replace("127.0.0.1", host);
        let provider = OpenAiProvider::new(&format!("{base}/v1"), None).unwrap();
        let listed = provider.models();
        if let Ok(line) = seen_by_proxy.recv_timeout(Duration::from_millis(200)) {
            panic!(
                "{host}: the request went to the proxy: {line:?}, and the client got {listed:?}"
            );
        }
        let ids: Vec<_> = listed.unwrap().into_iter().map(|m| m.id).collect();
        assert_eq!(ids, ["llama3.1"], "{host}");
        assert_eq!(
            server.join().unwrap()[0].line,
            "GET /v1/models HTTP/1.1",
            "{host}"
        );
    }
}
