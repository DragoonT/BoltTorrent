//! Issue #37: the journal in a running session, against a tracker on this computer. Nothing here
//! leaves it.

use std::{net::Ipv4Addr, path::Path, sync::Arc, time::Duration};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{
    AddTorrent, AddTorrentOptions, Id20, JournalEvent, JournalQuery, ManagedTorrent, Session,
    SessionOptions,
};

/// A one-piece torrent nobody has the data of.
fn torrent(name: &str, private: bool, tracker: Option<&str>) -> Vec<u8> {
    let mut out = b"d".to_vec();
    if let Some(t) = tracker {
        out.extend(format!("8:announce{}:{t}", t.len()).bytes());
    }
    out.extend(
        format!(
            "4:infod6:lengthi4e4:name{}:{name}12:piece lengthi16384e6:pieces20:{}",
            name.len(),
            "x".repeat(20)
        )
        .bytes(),
    );
    if private {
        out.extend(b"7:privatei1e");
    }
    out.extend(b"ee");
    out
}

async fn add(session: &Arc<Session>, dir: &Path, bytes: Vec<u8>) -> Arc<ManagedTorrent> {
    let handle = session
        .add_torrent(
            AddTorrent::from_bytes(bytes),
            Some(AddTorrentOptions {
                output_folder: Some(dir.to_str().unwrap().to_owned()),
                overwrite: true,
                ..Default::default()
            }),
        )
        .await
        .unwrap()
        .into_handle()
        .unwrap();
    until("live", || handle.live().is_some()).await;
    handle
}

async fn until(what: &str, mut f: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !f() {
        assert!(std::time::Instant::now() < deadline, "{what}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn events(session: &Session, hash: Id20) -> Vec<JournalEvent> {
    let q = JournalQuery {
        torrent: Some(hash),
        ..Default::default()
    };
    let lines = session.journal().query(&q);
    lines.into_iter().map(|e| e.event).collect()
}

/// A private tracker's address holds the user's key, and its answers and errors may repeat it:
/// the journal has the tracker's host and its words without the key.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_trackers_key_never_reaches_the_journal() {
    const KEY: &str = "0123456789abcdef0123456789abcdef";
    let server = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let url = format!("http://{}/{KEY}/announce?passkey={KEY}", server.local_addr().unwrap());
    let said = format!("Unregistered torrent, see {url}\nyour key is {KEY}");
    let answer = format!("d14:failure reason{}:{said}e", said.len());
    let serving = tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = server.accept().await else {
                return;
            };
            let _ = s.read(&mut [0; 4096]).await;
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", answer.len());
            let _ = s.write_all(head.as_bytes()).await;
            let _ = s.write_all(answer.as_bytes()).await;
            let _ = s.shutdown().await;
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let session = Session::new_with_opts(
        dir.path().join("out"),
        SessionOptions {
            dht: None,
            disable_local_service_discovery: true,
            listen: None,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let handle = add(&session, dir.path(), torrent("private", true, Some(&url))).await;
    let failed = |e: &JournalEvent| matches!(e, JournalEvent::TrackerFailed { .. });
    let hash = handle.info_hash();
    until("the refusal", || events(&session, hash).iter().any(failed)).await;
    let all = events(&session, hash);
    assert!(
        all.contains(&JournalEvent::TrackerAsked { host: "127.0.0.1".into() }),
        "{all:?}"
    );
    for event in &all {
        let (words, inside) = (event.text(), format!("{event:?}"));
        assert!(!words.contains(KEY) && !inside.contains(KEY), "{inside}");
    }
    let refusal = all.iter().find(|e| failed(e)).unwrap().text();
    assert!(refusal.contains("Unregistered torrent"), "{refusal}");
    serving.abort();
    session.stop().await;
}
