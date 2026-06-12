# Week 4 Assignment Report

**Student:** Samarth Adatia  
**School:** IIT Kharagpur

## Question 1: Broker Input/Output Data Flow for an LCD

The simulated sensor is the broker input. It publishes a `TemperatureReading`
once per second.

The LCD is a broker output. It subscribes to the broker and prints every
received reading in the terminal:

```text
LCD DISPLAY: 25.42 C
```

The implementation uses Tokio's broadcast channel as an in-process
publish/subscribe broker because the course's unreleased `hotaru_mqtt`
dependency was not included in the supplied materials.

## Question 2: Temperature Endpoint and Outpoint

The outpoint is `temperature_sensor_outpoint`. It simulates the sensor and
publishes readings into the broker.

The endpoint is `temperature_endpoint`, exposed at:

```text
GET /api/temperature
```

It returns the latest broker reading as JSON:

```json
{
  "temperature_c": 25.42,
  "timestamp_ms": 1781190000000
}
```

The additional `GET /api/history` endpoint returns up to 30 recent readings.

## Question 3: Temperature Dashboard

The dashboard is served at:

```text
GET /
```

The browser requests `/api/temperature` once per second and updates the
temperature, connection status, and last-update time.

## Testing

```bash
cargo fmt --check
cargo check
cargo run
```

Then open `http://localhost:3003`.

## Evidence to Add

### Figure 1: Live Temperature Dashboard

Save a screenshot of `http://localhost:3003` as
`screenshots/01-dashboard.png`.

![Figure 1 - Temperature dashboard](screenshots/01-dashboard.png)

### Figure 2: LCD Subscriber Output

Save a screenshot of the terminal showing multiple `LCD DISPLAY` messages as
`screenshots/02-lcd-terminal.png`.

![Figure 2 - LCD terminal output](screenshots/02-lcd-terminal.png)

### Figure 3: Temperature Endpoint JSON

Save a screenshot of `http://localhost:3003/api/temperature` as
`screenshots/03-temperature-api.png`.

![Figure 3 - Temperature endpoint](screenshots/03-temperature-api.png)
