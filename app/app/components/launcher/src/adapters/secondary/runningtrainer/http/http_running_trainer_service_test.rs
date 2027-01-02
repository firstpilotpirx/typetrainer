use super::HttpRunningTrainerService;
use crate::core::application::running_trainer_service::RunningTrainerService as _;

/// No program can listen at port 0.
#[tokio::test]
async fn a_port_nobody_answers_at_has_no_trainer() {
    assert_eq!(HttpRunningTrainerService.find(0).await, None);
}
