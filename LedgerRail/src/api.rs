use std::sync::Arc;
use axum::{
    extract::{ Path, State },
    http::StatusCode,
    response::IntoResponse,
    routing::{ get, post },
    Json,
    Router,
};
use uuid::Uuid;
use crate::{ db::Database, model::CreatePaymentRequest, observability::log_event, queue::Queue };
#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub queue: Queue,
}
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/payments", post(create_payment))
        .route("/payments/:id", get(get_payment))
        .with_state(state)
}
async fn create_payment(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreatePaymentRequest>
) -> impl IntoResponse {
    log_event(
        "api",
        "request_received",
        format!("reference={} merchant_id={}", payload.reference, payload.merchant_id)
    );
    let payment_id = format!("pay_{}", Uuid::new_v4().simple());
    let job_id = format!("job_{}", Uuid::new_v4().simple());
    if let Err(err) = state.db.insert_payment(&payment_id, &payload) {
        return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
    }
    if let Err(err) = state.queue.enqueue(&job_id, &payment_id) {
        return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
    }
    log_event("db", "payment_created", format!("payment_id={} status=pending", payment_id));
    log_event("queue", "job_enqueued", format!("job_id={} payment_id={}", job_id, payment_id));
    (
        StatusCode::CREATED,
        Json(
            serde_json::json!({
 "payment_id": payment_id,
 "job_id": job_id,
 "status": "pending"
 })
        ),
    ).into_response()
}
async fn get_payment(
    State(state): State<Arc<AppState>>,
    Path(payment_id): Path<String>
) -> impl IntoResponse {
    match state.db.get_payment(&payment_id) {
        Ok(Some(payment)) => (StatusCode::OK, Json(payment)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "payment not found").into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}
