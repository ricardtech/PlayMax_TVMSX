use jiff::Timestamp;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::RwLock;

use super::device_detector::DetectedDevice;

/// Sessão ativa de um dispositivo conectado via MSX.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceSession {
    pub device_id: String,
    pub brand: String,
    pub os_family: String,
    pub os_version: Option<String>,
    pub device_type: String,
    pub browser_engine: String,
    pub current_channel: Option<String>,
    pub last_speed_mbps: Option<f64>,
    pub last_ping_ms: Option<u64>,
    pub last_seen: Timestamp,
}

/// Métricas agregadas de tráfego e failover em tempo real.
#[derive(Debug, Serialize)]
pub struct TrafficSnapshot {
    pub total_bytes_streamed: u64,
    pub total_requests: u64,
    pub total_failovers: u64,
    pub active_streams: u64,
    pub uptime_seconds: i64,
    pub connected_devices_count: usize,
    pub brand_breakdown: HashMap<String, usize>,
    pub active_sessions: Vec<DeviceSession>,
}

/// Rastreador lock-free + sessão em memória para consumo mínimo de RAM.
pub struct TrafficTracker {
    pub started_at: Timestamp,
    pub total_bytes: AtomicU64,
    pub total_requests: AtomicU64,
    pub total_failovers: AtomicU64,
    pub active_streams: AtomicU64,
    sessions: RwLock<HashMap<String, DeviceSession>>,
}

impl TrafficTracker {
    pub fn new() -> Self {
        Self {
            started_at: Timestamp::now(),
            total_bytes: AtomicU64::new(0),
            total_requests: AtomicU64::new(0),
            total_failovers: AtomicU64::new(0),
            active_streams: AtomicU64::new(0),
            sessions: RwLock::new(HashMap::new()),
        }
    }

    pub fn add_bytes(&self, bytes: u64) {
        self.total_bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    pub fn inc_request(&self) {
        self.total_requests.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_failover(&self) {
        self.total_failovers.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_active_stream(&self) {
        self.active_streams.fetch_add(1, Ordering::Relaxed);
    }

    pub fn dec_active_stream(&self) {
        self.active_streams.fetch_sub(1, Ordering::Relaxed);
    }

    pub async fn upsert_device(
        &self,
        device_id: String,
        detected: &DetectedDevice,
        current_channel: Option<String>,
        speed_mbps: Option<f64>,
        ping_ms: Option<u64>,
    ) {
        let mut map = self.sessions.write().await;
        let entry = map.entry(device_id.clone()).or_insert_with(|| DeviceSession {
            device_id,
            brand: detected.brand.clone(),
            os_family: detected.os_family.clone(),
            os_version: detected.os_version.clone(),
            device_type: detected.device_type.clone(),
            browser_engine: detected.browser_engine.clone(),
            current_channel: None,
            last_speed_mbps: None,
            last_ping_ms: None,
            last_seen: Timestamp::now(),
        });

        entry.brand = detected.brand.clone();
        entry.os_family = detected.os_family.clone();
        entry.os_version = detected.os_version.clone();
        entry.last_seen = Timestamp::now();
        if current_channel.is_some() {
            entry.current_channel = current_channel;
        }
        if speed_mbps.is_some() {
            entry.last_speed_mbps = speed_mbps;
        }
        if ping_ms.is_some() {
            entry.last_ping_ms = ping_ms;
        }
    }

    pub async fn snapshot(&self) -> TrafficSnapshot {
        let now = Timestamp::now();
        let mut map = self.sessions.write().await;
        // Remove sessões inativas há mais de 30 minutos para manter RAM enxuta
        map.retain(|_, s| now.duration_since(s.last_seen).as_secs() < 1800);

        let mut brand_breakdown: HashMap<String, usize> = HashMap::new();
        for s in map.values() {
            *brand_breakdown.entry(s.brand.clone()).or_insert(0) += 1;
        }

        let mut sessions: Vec<DeviceSession> = map.values().cloned().collect();
        sessions.sort_by(|a, b| b.last_seen.cmp(&a.last_seen));

        TrafficSnapshot {
            total_bytes_streamed: self.total_bytes.load(Ordering::Relaxed),
            total_requests: self.total_requests.load(Ordering::Relaxed),
            total_failovers: self.total_failovers.load(Ordering::Relaxed),
            active_streams: self.active_streams.load(Ordering::Relaxed),
            uptime_seconds: now.duration_since(self.started_at).as_secs(),
            connected_devices_count: sessions.len(),
            brand_breakdown,
            active_sessions: sessions,
        }
    }
}
