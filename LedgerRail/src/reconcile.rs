#[derive(Clone, Default)]
pub struct Reconciler;
impl Reconciler {
    pub async fn tick(&self) {
        // Weak version: intentionally empty.
        // In the timeout hardening chapter this becomes meaningful.
    }
}
