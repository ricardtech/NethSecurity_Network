use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio::time::{sleep, Duration};
use crate::models::security::LatencyMetric;

pub struct LatencyMonitor {
    history: Arc<RwLock<Vec<LatencyMetric>>>,
}

impl LatencyMonitor {
    pub fn new() -> Self {
        Self {
            history: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub fn get_history(&self) -> Arc<RwLock<Vec<LatencyMetric>>> {
        self.history.clone()
    }

    pub async fn run(self: Arc<Self>) {
        loop {
            let start = Instant::now();
            let target = "1.1.1.1:53";
            let (latency, loss) = match tokio::time::timeout(Duration::from_millis(1500), TcpStream::connect(target)).await {
                Ok(Ok(_)) => {
                    (start.elapsed().as_secs_f64() * 1000.0, 0.0)
                }
                _ => {
                    (120.0, 100.0)
                }
            };

            let status = if loss > 0.0 {
                "Degradado".to_string()
            } else if latency < 15.0 {
                "Excelente".to_string()
            } else if latency < 35.0 {
                "Bom".to_string()
            } else {
                "Oscilando".to_string()
            };

            let now = chrono::Local::now().format("%H:%M:%S").to_string();
            let point = LatencyMetric {
                timestamp: now,
                latency_ms: (latency * 10.0).round() / 10.0,
                packet_loss_percent: loss,
                status,
            };

            {
                let mut hist = self.history.write().await;
                hist.push(point);
                if hist.len() > 30 {
                    hist.remove(0);
                }
            }

            sleep(Duration::from_secs(3)).await;
        }
    }
}
