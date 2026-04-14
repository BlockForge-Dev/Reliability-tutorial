use anyhow::Result;
use crate::db::Database;
#[derive(Clone)]
pub struct Queue {
 db: Database,
}
impl Queue {
 pub fn new(db: Database) -> Self {
 Self { db }
 }
 pub fn enqueue(&self, job_id: &str, payment_id: &str) -> Result<()> {
 self.db.insert_job(job_id, payment_id)
 }
 pub fn next(&self) -> Result<Option<(String, String, i64)>> {
 self.db.fetch_next_job()
 }
 pub fn mark_done(&self, job_id: &str) -> Result<()> {
 self.db.mark_job_done(job_id)
 }
 pub fn requeue(&self, job_id: &str) -> Result<()> {
 self.db.requeue_job(job_id)
 }
}