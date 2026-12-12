use std::{path::Path, sync::Mutex, time::Duration};

use anyhow::Context;
use rusqlite::{named_params, params, Connection};

/// SQLite-backed time series.
///
/// Samples are written by the agent collector and the native check runner.
/// Queries downsample with a time bucket so the panel always receives a
/// bounded number of points, regardless of how much history exists.
pub struct Store {
    connection: Mutex<Connection>,
}

impl Store {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        if let Some(parent) = Path::new(path).parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }

        let connection = Connection::open(path)
            .with_context(|| format!("failed to open SQLite database {path}"))?;
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL;
                 PRAGMA synchronous=NORMAL;
                 CREATE TABLE IF NOT EXISTS samples (
                     device_id TEXT NOT NULL,
                     metric TEXT NOT NULL,
                     ts INTEGER NOT NULL,
                     value REAL NOT NULL,
                     PRIMARY KEY (device_id, metric, ts)
                 ) WITHOUT ROWID;
                 CREATE TABLE IF NOT EXISTS check_results (
                     check_id TEXT NOT NULL,
                     ts INTEGER NOT NULL,
                     success INTEGER NOT NULL,
                     latency_ms REAL,
                     PRIMARY KEY (check_id, ts)
                 ) WITHOUT ROWID;",
            )
            .context("failed to initialize SQLite schema")?;
        connection.busy_timeout(Duration::from_secs(5))?;

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    pub fn insert_samples(
        &self,
        device_id: &str,
        ts: i64,
        samples: &[(&str, f64)],
    ) -> anyhow::Result<()> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| anyhow::anyhow!("SQLite mutex poisoned"))?;
        let transaction = connection.transaction()?;
        {
            let mut statement = transaction.prepare_cached(
                "INSERT OR REPLACE INTO samples (device_id, metric, ts, value)
                 VALUES (?1, ?2, ?3, ?4)",
            )?;
            for (metric, value) in samples {
                if value.is_finite() {
                    statement.execute(params![device_id, metric, ts, value])?;
                }
            }
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn series(
        &self,
        device_id: &str,
        metric: &str,
        since: i64,
        until: i64,
        bucket_secs: i64,
    ) -> anyhow::Result<Vec<[f64; 2]>> {
        let bucket = bucket_secs.max(1);
        let connection = self
            .connection
            .lock()
            .map_err(|_| anyhow::anyhow!("SQLite mutex poisoned"))?;
        let mut statement = connection.prepare_cached(
            "SELECT (ts / :bucket) * :bucket AS bucket, AVG(value)
             FROM samples
             WHERE device_id = :device AND metric = :metric
               AND ts >= :since AND ts <= :until
             GROUP BY bucket
             ORDER BY bucket",
        )?;
        let rows = statement.query_map(
            named_params! {
                ":bucket": bucket,
                ":device": device_id,
                ":metric": metric,
                ":since": since,
                ":until": until,
            },
            |row| {
                let ts: i64 = row.get(0)?;
                let value: f64 = row.get(1)?;
                Ok([ts as f64, value])
            },
        )?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn insert_check_result(
        &self,
        check_id: &str,
        ts: i64,
        success: bool,
        latency_ms: Option<f64>,
    ) -> anyhow::Result<()> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| anyhow::anyhow!("SQLite mutex poisoned"))?;
        connection.execute(
            "INSERT OR REPLACE INTO check_results (check_id, ts, success, latency_ms)
             VALUES (?1, ?2, ?3, ?4)",
            params![check_id, ts, success as i64, latency_ms],
        )?;
        Ok(())
    }

    pub fn check_uptime(&self, check_id: &str, since: i64) -> anyhow::Result<Option<f64>> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| anyhow::anyhow!("SQLite mutex poisoned"))?;
        let average: Option<f64> = connection.query_row(
            "SELECT AVG(success) FROM check_results WHERE check_id = ?1 AND ts >= ?2",
            params![check_id, since],
            |row| row.get(0),
        )?;
        Ok(average)
    }

    /// Delete samples older than `cutoff` (epoch seconds).
    pub fn cleanup(&self, cutoff: i64) -> anyhow::Result<()> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| anyhow::anyhow!("SQLite mutex poisoned"))?;
        connection.execute("DELETE FROM samples WHERE ts < ?1", params![cutoff])?;
        connection.execute("DELETE FROM check_results WHERE ts < ?1", params![cutoff])?;
        Ok(())
    }
}
