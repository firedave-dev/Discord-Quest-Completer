//! Downloads from the internet, with time limits.
//!
//! Without limits, a computer that is offline or on a very bad connection would
//! leave the interface waiting forever.

use std::sync::LazyLock;
use std::time::Duration;

use serde::de::IgnoredAny;
use tauri_plugin_http::reqwest::Client;

/// Longest time to reach a server.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Longest silence accepted during a download. The total time is not limited, so
/// that a slow but working connection can finish.
const SILENCE_TIMEOUT: Duration = Duration::from_secs(15);

/// Longest total time for an image. Images are optional: a game must not wait for them.
const IMAGE_TIMEOUT: Duration = Duration::from_secs(8);

static CLIENT: LazyLock<Client> = LazyLock::new(|| new_client(CONNECT_TIMEOUT, SILENCE_TIMEOUT));

fn new_client(connect: Duration, silence: Duration) -> Client {
    Client::builder()
        .connect_timeout(connect)
        .read_timeout(silence)
        .build()
        .expect("the download settings are valid")
}

/// Downloads a JSON document and returns it as text.
pub async fn json(url: &str) -> Result<String, String> {
    json_with(&CLIENT, url).await
}

async fn json_with(client: &Client, url: &str) -> Result<String, String> {
    let request = async {
        client.get(url).send().await?.error_for_status()?.text().await
    };
    let text = request.await.map_err(|e| describe(&e))?;

    // Some networks answer every request with their own login page.
    serde_json::from_str::<IgnoredAny>(&text).map_err(|_| "unexpected answer".to_string())?;
    Ok(text)
}

/// Downloads an image.
pub async fn image(url: &str) -> Result<Vec<u8>, String> {
    let request = async {
        let response = CLIENT.get(url).timeout(IMAGE_TIMEOUT).send().await?;
        response.error_for_status()?.bytes().await
    };
    request.await.map(|bytes| bytes.to_vec()).map_err(|e| describe(&e))
}

/// Short explanation of a failure, for the activity log.
fn describe(error: &tauri_plugin_http::reqwest::Error) -> String {
    if let Some(status) = error.status() {
        format!("error {}", status.as_u16())
    } else if error.is_timeout() {
        "no answer in time".to_string()
    } else if error.is_connect() {
        "no connection".to_string()
    } else {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Instant;

    /// Downloads from a local server that sends `answer`, or stays silent without one.
    fn download_from_server(answer: Option<&'static str>) -> Result<String, String> {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut connection, _) = server.accept().unwrap();
            let _ = connection.read(&mut [0; 2048]);
            match answer {
                Some(text) => connection.write_all(text.as_bytes()).unwrap(),
                None => std::thread::sleep(Duration::from_secs(5)),
            }
        });
        download(&url)
    }

    fn download(url: &str) -> Result<String, String> {
        let limit = Duration::from_millis(500);
        tauri::async_runtime::block_on(json_with(&new_client(limit, limit), url))
    }

    #[test]
    fn returns_the_document() {
        let answer = "HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\n[{\"id\":\"1\"}]";
        assert!(download_from_server(Some(answer)).is_err(), "cut before the end");

        let answer = "HTTP/1.1 200 OK\r\nContent-Length: 12\r\n\r\n[{\"id\":\"1\"}]";
        assert_eq!(download_from_server(Some(answer)), Ok(r#"[{"id":"1"}]"#.to_string()));
    }

    #[test]
    fn reports_a_server_error() {
        let answer = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n";
        assert_eq!(download_from_server(Some(answer)), Err("error 503".to_string()));
    }

    #[test]
    fn refuses_a_login_page() {
        let answer = "HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\n<html></html>";
        assert_eq!(download_from_server(Some(answer)), Err("unexpected answer".to_string()));
    }

    #[test]
    fn gives_up_when_the_server_stays_silent() {
        let start = Instant::now();
        assert_eq!(download_from_server(None), Err("no answer in time".to_string()));
        assert!(start.elapsed() < Duration::from_secs(4));
    }

    #[test]
    fn reports_a_missing_connection() {
        // Nothing listens on this port: it was free a moment ago.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert!(download(&format!("http://127.0.0.1:{port}")).is_err());
    }
}
