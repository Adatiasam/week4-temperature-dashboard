use std::{
    collections::VecDeque,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::get,
};
use rand::Rng;
use serde::Serialize;
use tokio::{
    sync::{RwLock, broadcast},
    time::{Duration, interval},
};

const DASHBOARD_HTML: &str = include_str!("../templates/dashboard.html");

#[derive(Clone, Debug, Serialize)]
struct TemperatureReading {
    temperature_c: f32,
    timestamp_ms: u128,
}

#[derive(Clone)]
struct TemperatureBroker {
    publisher: broadcast::Sender<TemperatureReading>,
    latest: Arc<RwLock<Option<TemperatureReading>>>,
    history: Arc<RwLock<VecDeque<TemperatureReading>>>,
}

impl TemperatureBroker {
    fn new() -> Self {
        let (publisher, _) = broadcast::channel(32);
        Self {
            publisher,
            latest: Arc::new(RwLock::new(None)),
            history: Arc::new(RwLock::new(VecDeque::with_capacity(30))),
        }
    }

    async fn publish(&self, reading: TemperatureReading) {
        *self.latest.write().await = Some(reading.clone());

        let mut history = self.history.write().await;
        if history.len() == 30 {
            history.pop_front();
        }
        history.push_back(reading.clone());

        // A send error only means there are currently no broadcast subscribers.
        let _ = self.publisher.send(reading);
    }

    fn subscribe(&self) -> broadcast::Receiver<TemperatureReading> {
        self.publisher.subscribe()
    }
}

/// ======== Question 1 START ========
///
/// Broker output flow for an LCD:
/// subscribe to the broker and display every received temperature.
async fn run_lcd(mut readings: broadcast::Receiver<TemperatureReading>) {
    while let Ok(reading) = readings.recv().await {
        println!("LCD DISPLAY: {:.2} C", reading.temperature_c);
    }
}
/// ======== Question 1 END ========

/// ======== Question 2 START ========
///
/// Outpoint/publisher: the simulated sensor produces a reading and sends it
/// into the broker once per second.
async fn temperature_sensor_outpoint(broker: TemperatureBroker) {
    let mut timer = interval(Duration::from_secs(1));

    loop {
        timer.tick().await;

        let temperature_c = {
            let mut rng = rand::rng();
            rng.random_range(22.0..31.0)
        };
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before Unix epoch")
            .as_millis();

        broker
            .publish(TemperatureReading {
                temperature_c,
                timestamp_ms,
            })
            .await;
    }
}

/// Endpoint: return the latest broker reading to a dashboard client.
async fn temperature_endpoint(State(broker): State<TemperatureBroker>) -> impl IntoResponse {
    match broker.latest.read().await.clone() {
        Some(reading) => Json(reading).into_response(),
        None => (StatusCode::SERVICE_UNAVAILABLE, "waiting for sensor data").into_response(),
    }
}

/// Endpoint: return recent readings so the data flow can be inspected.
async fn temperature_history(State(broker): State<TemperatureBroker>) -> impl IntoResponse {
    let readings: Vec<TemperatureReading> = broker.history.read().await.iter().cloned().collect();
    Json(readings)
}
/// ======== Question 2 END ========

/// ======== Question 3 START ========
///
/// Dashboard endpoint. The HTML polls `/api/temperature` and updates the
/// displayed value without reloading the page.
async fn dashboard() -> Html<&'static str> {
    Html(DASHBOARD_HTML)
}
/// ======== Question 3 END ========

#[tokio::main]
async fn main() {
    let broker = TemperatureBroker::new();

    tokio::spawn(run_lcd(broker.subscribe()));
    tokio::spawn(temperature_sensor_outpoint(broker.clone()));

    let app = Router::new()
        .route("/", get(dashboard))
        .route("/api/temperature", get(temperature_endpoint))
        .route("/api/history", get(temperature_history))
        .with_state(broker);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3003")
        .await
        .expect("could not bind to port 3003");

    println!("Dashboard: http://localhost:3003");
    println!("Temperature API: http://localhost:3003/api/temperature");
    axum::serve(listener, app).await.expect("server failed");
}
