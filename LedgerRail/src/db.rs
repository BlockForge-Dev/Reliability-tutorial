use anyhow::Result;
use chrono::Utc;
use rusqlite::{ params, Connection };
use crate::model::{ CreatePaymentRequest, Payment, PaymentStatus };
#[derive(Clone)]
pub struct Database {
    pub path: String,
}
impl Database {
    pub fn new(path: impl Into<String>) -> Self {
        Self { path: path.into() }
    }
    fn connect(&self) -> Result<Connection> {
        Ok(Connection::open(&self.path)?)
    }

    pub fn init(&self) -> Result<()> {
        let conn = self.connect()?;
        conn.execute_batch(
            "
 CREATE TABLE IF NOT EXISTS payments (
 id TEXT PRIMARY KEY,
 merchant_id TEXT NOT NULL,
 amount INTEGER NOT NULL,
 currency TEXT NOT NULL,
 reference TEXT NOT NULL,
 status TEXT NOT NULL,
 provider_ref TEXT,
 callback_url TEXT,
 created_at TEXT NOT NULL,
 updated_at TEXT NOT NULL
 );
 CREATE TABLE IF NOT EXISTS job_queue (
 job_id TEXT PRIMARY KEY,
 payment_id TEXT NOT NULL,
 status TEXT NOT NULL,
 attempts INTEGER NOT NULL DEFAULT 0,
 created_at TEXT NOT NULL
 );
 "
        )?;
        Ok(())
    }
    pub fn insert_payment(&self, id: &str, req: &CreatePaymentRequest) -> Result<()> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO payments (id, merchant_id, amount, currency, reference, status, 
provider_ref, callback_url, created_at, updated_at)
 VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, ?8, ?9)",
            params![
                id,
                req.merchant_id,
                req.amount,
                req.currency,
                req.reference,
                PaymentStatus::Pending.as_str(),
                req.callback_url,
                now,
                now
            ]
        )?;
        Ok(())
    }
    pub fn update_payment_status(
        &self,
        payment_id: &str,
        status: PaymentStatus,
        provider_ref: Option<&str>
    ) -> Result<()> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE payments SET status = ?1, provider_ref = COALESCE(?2, provider_ref), 
updated_at = ?3 WHERE id = ?4",
            params![status.as_str(), provider_ref, now, payment_id]
        )?;
        Ok(())
    }
    pub fn get_payment(&self, payment_id: &str) -> Result<Option<Payment>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT id, merchant_id, amount, currency, reference, status, provider_ref, 
callback_url, created_at, updated_at
 FROM payments WHERE id = ?1"
        )?;
        let result = stmt.query_row([payment_id], |row| {
            Ok(Payment {
                id: row.get(0)?,
                merchant_id: row.get(1)?,
                amount: row.get(2)?,
                currency: row.get(3)?,
                reference: row.get(4)?,
                status: PaymentStatus::from_str(&row.get::<_, String>(5)?),
                provider_ref: row.get(6)?,
                callback_url: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        });
        match result {
            Ok(payment) => Ok(Some(payment)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }
    pub fn insert_job(&self, job_id: &str, payment_id: &str) -> Result<()> {
        let conn = self.connect()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO job_queue (job_id, payment_id, status, attempts, created_at) VALUES 
(?1, ?2, 'queued', 0, ?3)",
            params![job_id, payment_id, now]
        )?;
        Ok(())
    }
    pub fn fetch_next_job(&self) -> Result<Option<(String, String, i64)>> {
        let conn = self.connect()?;
        let mut stmt = conn.prepare(
            "SELECT job_id, payment_id, attempts FROM job_queue WHERE status = 'queued' ORDER 
BY created_at LIMIT 1"
        )?;
        let result = stmt.query_row([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
        });
        match result {
            Ok((job_id, payment_id, attempts)) => {
                conn.execute(
                    "UPDATE job_queue SET status = 'processing', attempts = attempts + 1 WHERE
job_id = ?1",
                    params![job_id]
                )?;
                Ok(Some((job_id, payment_id, attempts + 1)))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(err.into()),
        }
    }
    pub fn mark_job_done(&self, job_id: &str) -> Result<()> {
        let conn = self.connect()?;
        conn.execute("UPDATE job_queue SET status = 'done' WHERE job_id = ?1", [job_id])?;
        Ok(())
    }
    pub fn requeue_job(&self, job_id: &str) -> Result<()> {
        let conn = self.connect()?;
        conn.execute("UPDATE job_queue SET status = 'queued' WHERE job_id = ?1", [job_id])?;
        Ok(())
    }
}
