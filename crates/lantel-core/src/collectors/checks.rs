use std::{sync::Arc, time::Duration};

use tokio::{net::TcpStream, time::Instant};

use crate::{
    config::CheckConfig,
    model::{now_epoch, AppState, Check},
};

struct Outcome {
    success: bool,
    latency_ms: Option<f64>,
    failures: Vec<String>,
}

pub fn spawn(state: Arc<AppState>) {
    if !state.config.checks.is_empty() {
        let state_for_init = state.clone();
        tokio::spawn(async move {
            state_for_init.cache.write().await.checks_updated_at = Some(now_epoch());
        });
    }

    for check in state.config.checks.clone() {
        let state = state.clone();
        tokio::spawn(async move {
            run(state, check).await;
        });
    }
}

async fn run(state: Arc<AppState>, check: CheckConfig) {
    let interval = Duration::from_secs(check.interval_seconds.max(5));
    loop {
        let started = Instant::now();
        let outcome = probe(&state, &check).await;
        let ts = now_epoch();

        let mut store_error = None;
        if let Err(error) =
            state
                .store
                .insert_check_result(&check.id, ts, outcome.success, outcome.latency_ms)
        {
            store_error = Some(format!("{error:#}"));
        }

        let uptime = state
            .store
            .check_uptime(&check.id, ts - 86_400)
            .ok()
            .flatten();
        let label = if check.name.is_empty() {
            check.id.clone()
        } else {
            check.name.clone()
        };

        let view = Check {
            id: check.id.clone(),
            key: check.id.clone(),
            label,
            device_id: check.device_id.clone(),
            group: check.group.clone(),
            success: outcome.success,
            latency_ms: outcome.latency_ms,
            uptime_24h: uptime,
            target: Some(check.target.clone()),
            last_check: Some(ts.to_string()),
            condition_failures: outcome.failures,
        };

        {
            let mut cache = state.cache.write().await;
            cache.native_checks.insert(check.id.clone(), view);
            cache.checks_updated_at = Some(ts);
            cache.checks_error = store_error;
        }

        let elapsed = started.elapsed();
        if elapsed < interval {
            tokio::time::sleep(interval - elapsed).await;
        }
    }
}

async fn probe(state: &AppState, check: &CheckConfig) -> Outcome {
    let timeout = Duration::from_millis(check.timeout_ms.max(500));
    match check.kind.to_ascii_lowercase().as_str() {
        "tcp" => probe_tcp(check, timeout).await,
        "http" => probe_http(state, check, timeout).await,
        other => Outcome {
            success: false,
            latency_ms: None,
            failures: vec![format!("unsupported check type: {other}")],
        },
    }
}

async fn probe_tcp(check: &CheckConfig, timeout: Duration) -> Outcome {
    let started = Instant::now();
    match tokio::time::timeout(timeout, TcpStream::connect(&check.target)).await {
        Ok(Ok(_stream)) => {
            let latency_ms = started.elapsed().as_secs_f64() * 1000.0;
            latency_outcome(check, latency_ms)
        }
        Ok(Err(error)) => Outcome {
            success: false,
            latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            failures: vec![format!("连接失败: {error}")],
        },
        Err(_) => Outcome {
            success: false,
            latency_ms: None,
            failures: vec!["连接超时".to_string()],
        },
    }
}

async fn probe_http(state: &AppState, check: &CheckConfig, timeout: Duration) -> Outcome {
    let started = Instant::now();
    match tokio::time::timeout(timeout, state.http.get(&check.target).send()).await {
        Ok(Ok(response)) => {
            let latency_ms = started.elapsed().as_secs_f64() * 1000.0;
            let status = response.status().as_u16();
            let status_ok = match check.expected_status {
                Some(expected) => status == expected,
                None => (200..300).contains(&status),
            };
            let latency = latency_outcome(check, latency_ms);
            if !status_ok {
                return Outcome {
                    success: false,
                    latency_ms: Some(latency_ms),
                    failures: vec![format!("HTTP {status}")],
                };
            }
            latency
        }
        Ok(Err(error)) => Outcome {
            success: false,
            latency_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
            failures: vec![format!("请求失败: {error}")],
        },
        Err(_) => Outcome {
            success: false,
            latency_ms: None,
            failures: vec!["请求超时".to_string()],
        },
    }
}

fn latency_outcome(check: &CheckConfig, latency_ms: f64) -> Outcome {
    match check.max_latency_ms {
        Some(max) if latency_ms > max => Outcome {
            success: false,
            latency_ms: Some(latency_ms),
            failures: vec![format!("延迟 {latency_ms:.0} ms > {max:.0} ms")],
        },
        _ => Outcome {
            success: true,
            latency_ms: Some(latency_ms),
            failures: Vec::new(),
        },
    }
}
