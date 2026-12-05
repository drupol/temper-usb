# temper-usb

`temper-usb` is a Rust command-line utility for reading temperature and humidity data from USB TEMPer thermometers and hygrometers on Linux.

It is a Rust implementation of the [temper.py](https://github.com/urwen/temper) tool, supporting both HIDRaw (`/dev/hidraw*`) and serial (`/dev/tty*`) interfaces with human-readable or JSON output.

## Supported Devices

This programme supports USB TEMPer devices with the following Vendor and Product IDs (`VID:PID`):

- `0c45:7401`
- `0c45:7402`
- `413d:2107`
- `1a86:5523`
- `1a86:e025`
- `3553:a001`

Supported firmware versions:

- `TEMPerF1.2`, `TEMPerF1.4`, `TEMPer1F1.`
- `TEMPerGold_V3.1`, `TEMPerGold_V3.3`, `TEMPerGold_V3.4`, `TEMPerGold_V3.5`
- `TEMPerX_V3.1`, `TEMPerX_V3.3`
- `TEMPer2_M12_V1.3`
- `TEMPer2_V3.7`, `TEMPer2_V3.9`
- `TEMPerHUM_V3.9`
- `TEMPer1F_H1V1.5F` (SHT20 sensors)
- `TEMPer2_V4.1`
- `TEMPer1F_V3.9`, `TEMPer1F_V4.1`

## Features

- **No Python runtime required**: Single native Rust binary suitable for servers and embedded Linux devices (e.g. Raspberry Pi).
- **Automatic USB discovery**: Enumerates connected USB devices via `/sys/bus/usb/devices` and automatically identifies supported sensors.
- **HIDRaw & Serial support**: Reads from both `/dev/hidraw*` and `/dev/tty*` TEMPer devices.
- **Flexible output formats**: Output readings in plain text (Celsius, Fahrenheit, and relative humidity) or JSON.
- **Custom device override**: Force querying a specific `VID:PID` pair with `--force`.
- **Protocol debugging**: Inspect raw hexadecimal firmware and sensor payloads with `--verbose`.

## Requirements

- **Linux**: Device enumeration relies on `/sys/bus/usb/devices` and `/dev/hidraw*` or `/dev/tty*`.

## Installation

### From crates.io

```bash
cargo install temper-usb
```

### From Source

Clone the repository and install locally using Cargo:

```bash
git clone https://github.com/drupol/temper-usb.git
cd temper-usb
cargo install --path .
```

Or build a release binary:

```bash
cargo build --release
```

The compiled binary will be located at `target/release/temper-usb`.

### With Nix

Run directly with Nix flakes:

```bash
nix run github:drupol/temper-usb
```

Or build locally:

```bash
nix build .#temper-usb
```

## Device Permissions (Linux)

Accessing `/dev/hidraw*` or `/dev/tty*` devices requires appropriate permissions.

Install the provided udev rule:

```bash
sudo cp udev/99-temper-usb.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

Unplug and replug your USB sensor afterwards.

For headless or SSH sessions (where `uaccess` does not apply), add your user account to the `plugdev` (HIDRaw) and/or `dialout` (serial) groups:

```bash
sudo usermod -aG plugdev,dialout "$USER"
```

Log out and log back in to apply the group change.

## Usage

```bash
temper-usb [OPTIONS]
```

### 1. List Connected USB Devices

List all detected USB devices (known TEMPer devices are marked with `*`):

```bash
temper-usb --list
```

Output the device list as JSON:

```bash
temper-usb --list --json
```

### 2. Read Temperature and Humidity

Read measurements from all detected supported TEMPer devices:

```bash
temper-usb
```

Example output:

```text
Bus 001 Dev 005 3553:a001 TEMPerX_V3.3 22.45C 72.41F 48% - - -
```

Output readings formatted as JSON:

```bash
temper-usb --json
```

### 3. Force a Specific Device ID or Inspect Raw Data

Force querying a specific `VID:PID` pair:

```bash
temper-usb --force 3553:a001
```

Inspect raw binary payloads returned by the device:

```bash
temper-usb --verbose
```

### Options

```text
  -l, --list              List all USB devices
      --json              Provide output as JSON
      --force <FORCE>     Force the use of the hex id; ignore other ids (VENDOR_ID:PRODUCT_ID)
      --verbose           Output binary data from thermometer
  -h, --help              Print help
  -V, --version           Print version
```

## Running Tests

Run the test suite:

```bash
cargo test
```

Run linter checks:

```bash
cargo clippy -- -D warnings
```

Verify formatting:

```bash
cargo fmt --check
```

## Acknowledgements & References

- Original Python [`temper.py`](https://github.com/urwen/temper) tool by [**@urwen**](https://github.com/urwen).

## Licence

This project is licensed under the European Union Public Licence v. 1.2 (EUPL-1.2).
See the [LICENSE](LICENSE) file for details.
