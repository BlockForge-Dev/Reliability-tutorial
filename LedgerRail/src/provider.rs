use anyhow::{ anyhow, Result };
use tokio::time::{ sleep, Duration };
use crate::model::{ Payment, ProviderSuccess };
#[derive(Clone, Default)]
pub struct FakeProvider;
impl FakeProvider {
    pub async fn charge(&self, payment: &Payment) -> Result<ProviderSuccess> {
        if payment.reference.contains("timeout") {
            sleep(Duration::from_secs(5)).await;
            return Err(anyhow!("provider request exceeded wait budget"));
        }
        if payment.reference.contains("fail") {
            return Err(anyhow!("provider rejected payment"));
        }
        sleep(Duration::from_millis(500)).await;
        Ok(ProviderSuccess {
            provider_ref: format!("prov_{}", &payment.id[..8]),
        })
    }
}
