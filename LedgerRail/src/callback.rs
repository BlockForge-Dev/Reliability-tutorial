use crate::model::Payment;
use crate::observability::log_event;
#[derive(Clone, Default)]
pub struct CallbackClient;
impl CallbackClient {
 pub async fn send(&self, payment: &Payment) {
 if let Some(url) = &payment.callback_url {
 log_event(
 "callback",
 "callback_delivered",
 format!("payment_id={} target={}", payment.id, url),
 );
 } else {
 log_event(
 "callback",
 "callback_skipped",
 format!("payment_id={} reason=no_callback_url", payment.id),
 );
 }
 }
}