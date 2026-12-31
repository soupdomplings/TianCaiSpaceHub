use super::*;
use std::{fs, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    task::JoinHandle,
    time::timeout,
};

const FIRST: &str = "200 OK\r\nContent-Length: 8\r\n\r\nabc";
const LAST: &str =
    "206 Partial Content\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 5\r\n\r\ndefgh";
const FULL: &str = "200 OK\r\nContent-Length: 8\r\n\r\nabcdefgh";

pub(in crate::gui) fn temporary_directory() -> tempfile::TempDir {
    // The system temporary root on macOS may itself be a symlink.
    tempfile::tempdir_in(std::env::temp_dir().canonicalize().unwrap()).unwrap()
}

pub(in crate::gui) async fn serve(
    responses: Vec<&'static str>,
) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/installer", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let (mut socket, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let mut request = String::new();
            let mut reader = BufReader::new(&mut socket);
            while !request.ends_with("\r\n\r\n") {
                assert!(reader.read_line(&mut request).await.unwrap() > 0);
            }
            requests.push(request.to_ascii_lowercase());
            socket
                .write_all(format!("HTTP/1.1 {response}").as_bytes())
                .await
                .unwrap();
            socket.shutdown().await.unwrap();
        }
        requests
    });
    (url, handle)
}

fn client() -> Client {
    Client::builder()
        .no_proxy()
        .no_gzip()
        .timeout(Duration::from_secs(4))
        .build()
        .unwrap()
}

fn fixture<'a>(url: &'a str, hash: &'a str) -> Package<'a> {
    Package {
        url,
        suffix: ".msix",
        size: None,
        sha256: Some(hash),
        limit: 16,
    }
}

impl Package<'_> {
    async fn get(&self, dir: &Path) -> Result<TempPath, Failure> {
        self.fetch(&client(), dir, || false, |_, _, _| {}).await
    }
}

#[tokio::test]
async fn interrupted_twice_resumes_even_without_manifest_length_and_hashes_the_prefix() {
    let (url, requests) = serve(vec![
        FIRST,
        "503 Service Unavailable\r\nContent-Length: 0\r\n\r\n",
        "206 Partial Content\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 5\r\n\r\nde",
        "206 Partial Content\r\nContent-Range: bytes 5-7/8\r\nContent-Length: 3\r\n\r\nfgh",
    ])
    .await;
    let tmp = temporary_directory();
    let dir = tmp.path();
    let digest = hex::encode_upper(Sha256::digest(b"abcdefgh"));
    let p = fixture(&url, &digest);
    assert!(matches!(p.get(dir).await, Err(Failure::Interrupted(3))));
    assert!(matches!(p.get(dir).await, Err(Failure::Http(_, 3))));
    assert!(matches!(p.get(dir).await, Err(Failure::Interrupted(5))));
    let events = std::cell::RefCell::new(Vec::new());
    let path = p
        .fetch(
            &client(),
            dir,
            || false,
            |done, total, resumed| events.borrow_mut().push((done, total, resumed)),
        )
        .await
        .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"abcdefgh");
    assert!(path.to_str().unwrap().ends_with(".msix"));
    assert_eq!(events.borrow()[0], (5, Some(8), true));
    assert_eq!(events.borrow().last(), Some(&(8, Some(8), true)));
    drop(path);
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
    let sent = requests.await.unwrap();
    assert!(sent[0].contains("accept-encoding: identity"));
    assert!(!sent[0].contains("range:"));
    for (i, n) in [(1, 3), (2, 3), (3, 5)] {
        assert!(sent[i].contains(&format!("range: bytes={n}-")));
    }
}

#[tokio::test]
async fn ignored_or_invalid_range_never_appends_the_wrong_bytes() {
    for second in [
        FULL,
        "416 Range Not Satisfiable\r\nContent-Range: bytes */8\r\nContent-Length: 0\r\n\r\n",
        "206 Partial Content\r\nContent-Range: bytes 2-7/8\r\nContent-Length: 6\r\n\r\ncdefgh",
        "206 Partial Content\r\nContent-Range: bytes 3-6/8\r\nContent-Length: 4\r\n\r\ndefg",
        "206 Partial Content\r\nContent-Range: bytes 3-8/9\r\nContent-Length: 6\r\n\r\ndefghi",
        "206 Partial Content\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 4\r\n\r\ndefg",
        "206 Partial Content\r\nContent-Range: bytes 3-7/8\r\nContent-Encoding: gzip\r\nContent-Length: 5\r\n\r\ndefgh",
    ] {
        let mut responses = vec![FIRST, second];
        if second != FULL {
            responses.push(FULL);
        }
        let (url, requests) = serve(responses).await;
        let tmp = temporary_directory();
        let hash = hex::encode(Sha256::digest(b"abcdefgh"));
        let p = Package {
            size: Some(8),
            ..fixture(&url, &hash)
        };
        assert!(matches!(
            p.get(tmp.path()).await,
            Err(Failure::Interrupted(3))
        ));
        assert_eq!(
            fs::read(p.get(tmp.path()).await.unwrap()).unwrap(),
            b"abcdefgh"
        );
        let sent = requests.await.unwrap();
        assert!(sent[1].contains("range: bytes=3-"));
        if second != FULL {
            assert!(!sent[2].contains("range:"));
        }
    }
}

#[tokio::test]
async fn new_digest_does_not_resume_and_a_bad_prefix_is_discarded_after_verification() {
    let (url, requests) = serve(vec![FIRST, FULL, LAST, FULL]).await;
    let tmp = temporary_directory();
    let dir = tmp.path();
    let hash = hex::encode(Sha256::digest(b"abcdefgh"));
    let p = fixture(&url, &hash);
    assert!(matches!(p.get(dir).await, Err(Failure::Interrupted(3))));
    let part = fs::read_dir(dir).unwrap().next().unwrap().unwrap().path();
    fs::write(&part, b"xyz").unwrap();
    assert!(matches!(
        fixture(&url, "other").get(dir).await,
        Err(Failure::Checksum(_))
    ));
    assert!(matches!(p.get(dir).await, Err(Failure::Checksum(_))));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 0);
    assert!(p.get(dir).await.is_ok());
    let sent = requests.await.unwrap();
    assert!(!sent[1].contains("range:"));
    assert!(sent[2].contains("range: bytes=3-"));
    assert!(!sent[3].contains("range:"));
}

#[tokio::test]
async fn unpinned_image_requires_a_matching_strong_etag() {
    let first = "200 OK\r\nETag: \"v1\"\r\nContent-Length: 8\r\n\r\nabc";
    let last = "206 Partial Content\r\nETag: \"v1\"\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 5\r\n\r\ndefgh";
    let changed = "206 Partial Content\r\nETag: \"v2\"\r\nContent-Range: bytes 3-7/8\r\nContent-Length: 5\r\n\r\nwrong";
    let weak = "200 OK\r\nETag: W/\"v1\"\r\nContent-Length: 8\r\n\r\nabc";
    let (url, requests) = serve(vec![first, last, first, changed, FULL, weak, FULL]).await;
    let tmp = temporary_directory();
    let p = Package {
        suffix: ".dmg",
        sha256: None,
        ..fixture(&url, "")
    };
    for expected in [3, 3, 0] {
        assert!(matches!(p.get(tmp.path()).await,Err(Failure::Interrupted(n)) if n==expected));
        assert_eq!(
            fs::read(p.get(tmp.path()).await.unwrap()).unwrap(),
            b"abcdefgh"
        );
    }
    let sent = requests.await.unwrap();
    for i in [1, 3] {
        assert!(sent[i].contains("if-range: \"v1\""));
        assert!(sent[i].contains("range: bytes=3-"));
    }
    assert!(!sent[4].contains("range:"));
    assert!(!sent[6].contains("range:"));
}

#[tokio::test]
async fn cancelling_a_resumed_download_discards_the_claimed_prefix() {
    let (url, requests) = serve(vec![FIRST, LAST, FULL]).await;
    let tmp = temporary_directory();
    let hash = hex::encode(Sha256::digest(b"abcdefgh"));
    let p = fixture(&url, &hash);
    assert!(matches!(
        p.get(tmp.path()).await,
        Err(Failure::Interrupted(3))
    ));
    let cancel = std::cell::Cell::new(false);
    let result = p
        .fetch(
            &client(),
            tmp.path(),
            || cancel.get(),
            |_, _, resumed| {
                cancel.set(resumed);
            },
        )
        .await;
    assert!(matches!(result, Err(Failure::Cancelled)));
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
    assert!(p.get(tmp.path()).await.is_ok());
    let sent = requests.await.unwrap();
    assert!(sent[1].contains("range: bytes=3-"));
    assert!(!sent[2].contains("range:"));
}

#[tokio::test]
async fn expired_and_linked_prefixes_are_not_used_or_written_through() {
    let (url, requests) = serve(vec![FIRST, FIRST, FULL]).await;
    let tmp = temporary_directory();
    let dir = tmp.path();
    let hash = hex::encode(Sha256::digest(b"abcdefgh"));
    let p = fixture(&url, &hash);
    assert!(matches!(p.get(dir).await, Err(Failure::Interrupted(3))));
    let part = fs::read_dir(dir).unwrap().next().unwrap().unwrap().path();
    let old = std::time::SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60);
    let unrelated = dir.join("unrelated.part");
    fs::write(&unrelated, b"local").unwrap();
    for path in [&part, &unrelated] {
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(old)
            .unwrap();
    }
    assert!(matches!(p.get(dir).await, Err(Failure::Interrupted(3))));
    let linked = dir.join("linked");
    fs::hard_link(&part, &linked).unwrap();
    assert_eq!(fs::read(p.get(dir).await.unwrap()).unwrap(), b"abcdefgh");
    assert_eq!(fs::read(&linked).unwrap(), b"abc");
    assert_eq!(fs::read(&unrelated).unwrap(), b"local");
    assert!(
        requests
            .await
            .unwrap()
            .iter()
            .all(|r| !r.contains("range:"))
    );
}
