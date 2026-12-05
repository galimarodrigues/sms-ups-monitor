# SMS UPS Monitor

A local monitor for the **SMS Manager Net4+ Expert 1400 VA (µSM1400BI Expert)**
connected over USB to a Mac with Apple Silicon. The collector is written in Rust
and displays readings in a local web interface or a macOS application window.
History is stored in a local SQLite database.

This project is independent of SMS PowerView. The protocol was investigated with
a physical device. See [docs/protocolo.md](docs/protocolo.md) for captured
frames, references, and limitations.

## Dashboard

![Dashboard displaying live UPS readings](docs/images/dashboard.png)

The screenshot shows the English-language interface with real readings
from the tested UPS.

## Features

- Input and output voltage, output frequency, and reported temperature.
- UPS-reported battery indicator and output load.
- Mains or battery operation, validated by disconnecting and restoring mains power.
- Recent history in charts and a table, CSV export of readings, and outage summaries.
- Communication status and browser alerts while the dashboard is open and notifications are allowed.

The battery indicator changes with operating conditions and has not been
calibrated as remaining battery capacity. Battery and load percentages are
interpretations of protocol fields. Watts, energy in Wh, runtime, and charging
time are not available as validated measurements. Charts show the latest 120
samples. The outage table shows up to 50 recent events, and summaries cover the
rolling last 24 hours, 7 days, and 30 days.

An outage is recorded when a reading indicates battery operation. Conditions
other than a complete power failure can cause the UPS to switch to battery.
Timestamps and durations depend on the polling interval. Events that occur while
the monitor is stopped are not captured. Durations with communication gaps are
flagged and excluded from summary totals.

## Use the macOS application

Open `Monitor do Nobreak.app` in Finder. Connect the USB cable to the UPS and
Mac. The application window displays the dashboard and starts collecting data.
Closing the window stops the application and collection. The application does
not start automatically when you log in.

History is stored at `~/Library/Application Support/SMS UPS Monitor/historico.sqlite3`
and persists between runs. Notifications in the application window use WebKit
and their delivery still needs validation. A locally built application is not
signed with a developer certificate or notarized.

To build the `.app` from source, install stable Rust and the Xcode command-line
tools, then run `./mac/build.sh`. The result is written to
`build/Monitor do Nobreak.app`. The script also generates the icon from
`mac/icone.png` using the macOS `sips` and `iconutil` tools.

## Use the terminal and browser

Build requirements are stable Rust, Cargo, and the Xcode command-line tools. The
tested platform is macOS on Apple Silicon. From the project directory:

```sh
cargo run --locked -- probe
cargo run --locked -- read
cargo run --locked -- serve
```

`probe` identifies the HID converter. `read` requests a single measurement;
`read --trace` displays received reports for diagnosis. `serve` starts collection
and the dashboard at <http://127.0.0.1:8787/>. Stop it with Control+C. By default,
it collects every 10 seconds and creates `sms-ups-monitor.sqlite3` in the
current directory. To choose the database path, port, and polling interval:

```sh
cargo run --locked -- serve --db ./historico.sqlite3 --port 8787 --interval 10
```

In the browser, click **Ativar alertas** and allow notifications to receive
alerts while the tab remains open. The **Exportar histórico CSV** button
downloads the available measurements. The `horario_unix_ms` column contains
milliseconds since January 1, 1970, in UTC. Missing values in older readings
are left blank. Use the flag buttons in the dashboard header to switch between
Brazilian Portuguese and English. Your selection is saved locally.

## How it works

macOS identifies the Cypress converter as USB HID `04b4:5500`. The transport
uses HIDAPI and configures the converter's UART for 2400 baud, 8N1. The
collector sends a read-only measurement query using the SMS single-phase
protocol and validates the response length, delimiters, and checksum before
producing a reading.

- `src/transport.rs` implements HID access, transmission, and timeouts.
- `src/protocol.rs` interprets and validates responses.
- `src/storage.rs` stores measurements and transitions in SQLite.
- `src/monitor.rs` runs collection and serves the local HTTP dashboard.
- `src/web/` contains the interface, and `mac/` contains the macOS wrapper.

Other devices using the converter may share the same VID/PID. The project has
been tested with the model listed above. Linux support and other models require
validation. The current code implements only the measurement query and exposes
no UPS control commands.

## Development and tests

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Tests cover interpretation of real frames captured from the device, checksums,
timeouts, preservation of older data, and outage calculations. Unit tests do not
replace hardware validation. Building and running tests do not require the UPS
to be connected.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for reporting problems, sharing hardware
test results, and proposing changes.

## Licenses and references

The project's own code is licensed under the [MIT License](LICENSE). See
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party components and
distribution requirements. Protocol details and consulted sources are documented
in [docs/protocolo.md](docs/protocolo.md).
