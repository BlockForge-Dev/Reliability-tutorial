use anyhow::Result;
use std::sync::Arc;
use tokio::time::{sleep, timeout, Duration};
use crate::{
 callback::CallbackClient,
 config,
 db::Database,
 model::PaymentStatus,
 observability::log_event,
 provider::FakeProvider,
 queue::Queue,
};
#[derive(Clone)]
pub struct Worker {
 pub db: Database,
 pub queue: Queue,
 pub provider: FakeProvider,
 pub callback: CallbackClient,
}
impl Worker {
 pub async fn run_forever(self: Arc<Self>) {
 loop {
 if let Err(err) = self.tick().await {
 log_event("worker", "tick_error", format!("error={}", err));
 }
 sleep(Duration::from_millis(config::WORKER_POLL_MS)).await;
 }
 }
 async fn tick(&self) -> Result<()> {
 let Some((job_id, payment_id, attempt)) = self.queue.next()? else {
 return Ok(());
 };
 log_event(
 "worker",
 "job_picked",
 format!("job_id={} payment_id={} attempt={}", job_id, payment_id, attempt),
 );
 self.db.update_payment_status(&payment_id, PaymentStatus::Processing, None)?;
 let payment = self.db.get_payment(&payment_id)?.expect("payment should exist");
 log_event("provider", "charge_started", format!("payment_id={}", payment.id));
 let result = timeout(
 Duration::from_millis(config::PROVIDER_TIMEOUT_MS),
 self.provider.charge(&payment),
 )
 .await;
 match result {
 Ok(Ok(success)) => {
 log_event(
 "provider",
 "charge_succeeded",
 format!("payment_id={} provider_ref={}", payment.id, 
success.provider_ref),
 );
 self.db
 .update_payment_status(&payment.id, PaymentStatus::Succeeded, 
Some(&success.provider_ref))?;
 self.queue.mark_done(&job_id)?;
 let updated = self.db.get_payment(&payment.id)?.unwrap();
 self.callback.send(&updated).await;
 }
 Ok(Err(err)) => {
 log_event(
 "provider",
 "charge_failed",
 format!("payment_id={} error={}", payment.id, err),
 );
 self.db.update_payment_status(&payment.id, PaymentStatus::Failed, None)?;
 self.queue.mark_done(&job_id)?;
 }
 Err(_) => {
 log_event("provider", "request_timed_out", format!("payment_id={}", 
payment.id));
 self.db.update_payment_status(&payment.id, PaymentStatus::Failed, None)?;
 self.queue.requeue(&job_id)?;
 log_event(
 "worker",
 "retrying_now",
 format!("payment_id={} reason=timeout", payment.id),
 );
 }
 }
 Ok(())
 }
}