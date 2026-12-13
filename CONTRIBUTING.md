# Contributing

Thank you for helping improve SMS UPS Monitor. Bug reports, documentation,
testing on hardware, and code changes are welcome.

## Report a problem or share a hardware result

Open a GitHub issue using the appropriate template. Include the exact UPS model,
firmware if known, operating system and version, CPU architecture, connection details, and the
commands used. For a bug, describe the expected and observed behavior and steps
to reproduce it. For hardware reports, distinguish confirmed readings from
assumptions and note whether the USB interface was positively identified.

Logs, screenshots, and captured responses can contain personal or device
information. Review them before posting and remove anything you do not wish to
publish. Do not include credentials or a copy of your SQLite history.

Read-only diagnostics are preferred. Do not send unverified commands, change
UPS settings, disconnect power to critical loads, or run a discharge test as
part of routine issue reporting. A controlled hardware test should be performed
only when the operator understands its effect on connected equipment.

## Propose a change

For a substantial change or a new UPS model, consider opening an issue to discuss
the approach and evidence. Fork the repository, create a branch, and make a focused
change. Open a pull request describing the problem, the change, verification,
and any hardware tested. Keep unrelated changes separate and update the README
or protocol notes when behavior or protocol knowledge changes.

From the repository root, run:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The hardware-independent tests can run without a connected UPS. Hardware
results should state the model, platform, and observations. Never present
simulated data as a hardware test. Keep USB transport, protocol interpretation,
and storage separated when adding support.

By submitting a contribution for inclusion, you agree to license your contribution
under the project's [MIT License](LICENSE). Check third-party license and
attribution requirements before contributing code or assets. See
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
