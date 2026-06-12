# HCR Week 4 Assignment: Temperature Broker and Dashboard

**Student:** Samarth Adatia  
**School:** IIT Kharagpur

This repository answers all three Week 4 questions:

1. Broker input/output data flow for an LCD.
2. Endpoint/outpoint for reading temperature data from a sensor simulator.
3. Dashboard that displays temperature data.

## Data Flow

```text
Temperature sensor simulator (outpoint / publisher)
                  |
                  | TemperatureReading
                  v
        In-process pub/sub broker
             |             |
             v             v
       LCD subscriber   HTTP endpoint
       (terminal)       /api/temperature
                             |
                             v
                       Web dashboard
```

The course lecture refers to the unreleased `hotaru_mqtt` package. Because that
package is not included in the supplied course folder, this submission uses
Tokio channels as a small in-process publish/subscribe broker. The sensor,
LCD, and dashboard remain decoupled and can be moved to MQTT later without
changing the `TemperatureReading` message.

## Run

Install Rust, then run:

```bash
cargo run
```

Open:

```text
http://localhost:3003
```

The terminal acts as the LCD and prints every new temperature. The dashboard
requests the latest value from `/api/temperature` once per second.

Stop the server with `Ctrl+C`.

## Verify

```bash
cargo fmt --check
cargo check
```

Expected behavior:

- Terminal prints lines such as `LCD DISPLAY: 25.42 C`.
- `http://localhost:3003/api/temperature` returns JSON.
- Dashboard temperature and status update automatically.

## Evidence

Add these screenshots before submission:

```text
screenshots/01-dashboard.png
screenshots/02-lcd-terminal.png
screenshots/03-temperature-api.png
```

![Dashboard placeholder](screenshots/01-dashboard.png)

![LCD terminal placeholder](screenshots/02-lcd-terminal.png)

![Temperature API placeholder](screenshots/03-temperature-api.png)

## Submission

Submit the GitHub repository URL. Do not commit the generated `target/` folder.
