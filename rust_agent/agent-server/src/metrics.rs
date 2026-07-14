use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde::Serialize;

/// Process-wide latency and failure counters, consumed by `GET /metrics` and
/// the Week 6 dashboard (FR-22, NFR-09). Populated by the metrics middleware on
/// every request.
#[derive(Default)]
pub struct Metrics {
    requests_total: AtomicU64,
    failures_total: AtomicU64,
    latency_ms_sum: AtomicU64,
    per_route: Mutex<HashMap<String, RouteCounter>>,
}

#[derive(Default, Clone)]
struct RouteCounter {
    requests: u64,
    failures: u64,
    latency_ms_sum: u64,
}

impl Metrics {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record one completed request. `failure` is true for 5xx responses and
    /// hard upstream failures.
    pub fn record(&self, route: &str, latency_ms: u64, failure: bool) {
        self.requests_total.fetch_add(1, Ordering::Relaxed);
        self.latency_ms_sum.fetch_add(latency_ms, Ordering::Relaxed);
        if failure {
            self.failures_total.fetch_add(1, Ordering::Relaxed);
        }
        let mut map = self.per_route.lock().unwrap();
        let entry = map.entry(route.to_string()).or_default();
        entry.requests += 1;
        entry.latency_ms_sum += latency_ms;
        if failure {
            entry.failures += 1;
        }
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let requests = self.requests_total.load(Ordering::Relaxed);
        let failures = self.failures_total.load(Ordering::Relaxed);
        let latency_sum = self.latency_ms_sum.load(Ordering::Relaxed);
        let routes = self
            .per_route
            .lock()
            .unwrap()
            .iter()
            .map(|(route, c)| RouteMetrics {
                route: route.clone(),
                requests: c.requests,
                failures: c.failures,
                avg_latency_ms: avg(c.latency_ms_sum, c.requests),
            })
            .collect();

        MetricsSnapshot {
            requests_total: requests,
            failures_total: failures,
            failure_rate: if requests == 0 {
                0.0
            } else {
                failures as f64 / requests as f64
            },
            avg_latency_ms: avg(latency_sum, requests),
            routes,
        }
    }
}

fn avg(sum: u64, count: u64) -> f64 {
    if count == 0 {
        0.0
    } else {
        sum as f64 / count as f64
    }
}

#[derive(Debug, Serialize)]
pub struct MetricsSnapshot {
    pub requests_total: u64,
    pub failures_total: u64,
    pub failure_rate: f64,
    pub avg_latency_ms: f64,
    pub routes: Vec<RouteMetrics>,
}

#[derive(Debug, Serialize)]
pub struct RouteMetrics {
    pub route: String,
    pub requests: u64,
    pub failures: u64,
    pub avg_latency_ms: f64,
}
