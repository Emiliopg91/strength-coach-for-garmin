use std::{
    io::{Read, Write},
    net::TcpListener,
    time::Duration,
};

use crate::garmin::connect::client::{Connectivity, GarminError};

/// URL of a local server that answers one request with each of `statuses`, then shuts down.
fn serve(statuses: &'static [&'static str]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for status in statuses {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 1024]);
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
            );
        }
    });
    url
}

/// URL nothing listens on.
fn closed_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    format!("http://{}", listener.local_addr().unwrap())
}

#[tokio::test]
async fn any_answer_but_a_server_error_is_reachable() {
    let connectivity = Connectivity::default();
    connectivity.check(&serve(&["404 Not Found"])).await;
    assert!(connectivity.is_reachable());
}

#[tokio::test]
async fn a_single_failed_check_is_not_an_outage() {
    let connectivity = Connectivity::default();
    let url = serve(&["503 Service Unavailable", "404 Not Found"]);
    connectivity.check(&url).await;
    assert!(connectivity.is_reachable());
}

#[tokio::test]
async fn server_errors_are_an_outage_until_it_answers_again() {
    let connectivity = Connectivity::default();
    let url = serve(&[
        "503 Service Unavailable",
        "503 Service Unavailable",
        "404 Not Found",
    ]);
    connectivity.check(&url).await;
    assert!(!connectivity.is_reachable());
    connectivity.check(&url).await;
    assert!(connectivity.is_reachable());
}

#[tokio::test]
async fn requests_are_not_started_while_unreachable() {
    let connectivity = Connectivity::default();
    assert!(connectivity.run(async { Ok(()) }).await.is_ok());

    connectivity.check(&closed_url()).await;
    let res: Result<(), _> = connectivity
        .run(async { panic!("The request was started") })
        .await;
    assert!(matches!(res, Err(GarminError::Unreachable)));
}

#[tokio::test]
async fn only_coming_back_from_an_outage_is_a_recovery() {
    let connectivity = Connectivity::default();
    let recovered = async || {
        tokio::time::timeout(Duration::from_millis(50), connectivity.recovered())
            .await
            .is_ok()
    };

    connectivity.check(&serve(&["404 Not Found"])).await;
    assert!(!recovered().await);
    connectivity.check(&closed_url()).await;
    assert!(!recovered().await);

    connectivity.check(&serve(&["404 Not Found"])).await;
    assert!(recovered().await);
    assert!(!recovered().await);
}

/// The next check isn't due for a minute: it only happens in time if the failure brings it forward.
#[tokio::test]
async fn a_request_failing_for_an_outage_triggers_a_check() {
    let connectivity = Connectivity::default();
    let url = serve(&["404 Not Found"]);

    let outage = async {
        // Once the first check, the only one the server answers, is done
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(connectivity.is_reachable());
        let _ = connectivity
            .run::<()>(async {
                Err(GarminError::Api {
                    status: 503,
                    message: String::new(),
                })
            })
            .await;
        while connectivity.is_reachable() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        futures_util::future::select(Box::pin(connectivity.watch(&url)), Box::pin(outage)).await;
    })
    .await
    .expect("The outage was not noticed");
}
