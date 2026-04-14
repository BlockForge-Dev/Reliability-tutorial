use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaymentRequest {
 pub merchant_id: String,
 pub amount: i64,
 pub currency: String,
 pub reference: String,
 pub callback_url: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payment {
 pub id: String,
 pub merchant_id: String,
 pub amount: i64,
 pub currency: String,
 pub reference: String,
 pub status: PaymentStatus,
 pub provider_ref: Option<String>,
 pub callback_url: Option<String>,
 pub created_at: String,
 pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PaymentStatus {
 Pending,
 Processing,
 Succeeded,
 Failed,
}

impl PaymentStatus {
 pub fn as_str(&self) -> &'static str {
 match self {
 Self::Pending => "pending",
 Self::Processing => "processing",
 Self::Succeeded => "succeeded",
 Self::Failed => "failed",
 }
 }

 pub fn from_str(value: &str) -> Self {
 match value {
 "processing" => Self::Processing,
 "succeeded" => Self::Succeeded,
 "failed" => Self::Failed,
 _ => Self::Pending,
 }
 }
}

#[derive(Debug, Clone)]
pub struct ProviderSuccess {
 pub provider_ref: String,
}