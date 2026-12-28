//! Serves the trainer until it is asked to stop.

use std::io;
use std::time::Duration;

use axum::Router;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::time::sleep;

/// How long an open request may go on; a browser holds idle connections much longer.
const LAST_ANSWERS: Duration = Duration::from_secs(1);

/// Answers requests until `stop` is over, then ends within a second.
pub(crate) async fn serve(
    listener: TcpListener,
    router: Router,
    stop: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let (asked, heard) = oneshot::channel();
    let server = axum::serve(listener, router).with_graceful_shutdown(async move {
        stop.await;
        let _ = asked.send(());
    });
    tokio::select! {
        ended = server.into_future() => ended,
        () = last_answers(heard) => Ok(()),
    }
}

async fn last_answers(asked: oneshot::Receiver<()>) {
    if asked.await.is_err() {
        // WHY: The server ended by itself; its own answer counts.
        std::future::pending::<()>().await;
    }
    sleep(LAST_ANSWERS).await;
}

#[cfg(test)]
#[path = "http_server_runner_test.rs"]
mod http_server_runner_test;
