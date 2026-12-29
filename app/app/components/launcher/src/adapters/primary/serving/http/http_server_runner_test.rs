use tokio::sync::oneshot;
use tokio::time::Instant;

use super::{LAST_ANSWERS, last_answers};

#[tokio::test]
async fn waits_a_second_for_open_requests() {
    let (asked, heard) = oneshot::channel();
    asked.send(()).unwrap();
    let before = Instant::now();

    last_answers(heard).await;

    assert!(before.elapsed() >= LAST_ANSWERS);
}
