# KeyLab — Assignment 2

A desktop keyboard tester written in Rust with a Tauri GUI (plain HTML, CSS and JavaScript, no Node.js required). Rust owns the test state, input validation, counters, hold timing and report export. The frontend displays the keyboard and forwards key events.

## Run on Windows
Install Rust, MSVC C++ Build Tools and Microsoft Edge WebView2 Runtime if missing. Open this folder (the one containing Cargo.toml) in PyCharm or a terminal, then run `cargo run`. Run `cargo test` for the three small unit tests. The first build downloads dependencies. Windows application control may block unsigned build scripts; consult the policy administrator if applicable.

## Usage
Click the window and press keys. Dark teal means tested, bright teal means currently held. Change the ANSI layout using the selector. Reset clears the session. Export writes keylab-report.txt in the current working directory, replacing any previous report. Statistics include all supported keys pressed in the session; completion and report rows refer to the selected layout.

## Rust techniques (src/main.rs)
- TryFrom / TryInto: Key conversion and validation in key_event.
- Error handling: Result and ? for validation, mutex access and file output.
- Closures: map/filter operations and predicates in snapshot and key_event.
- Higher-order functions: count_keys accepts a predicate.
- while let: report queue processing in export_report.

## Limitations
KeyboardEvent.code describes physical key positions in the focused WebView. OS-reserved shortcuts, Fn, and some special keys may not be delivered. The 60% layout is a simplified ANSI layout; physical models differ. Hold time is software event-processing time, not hardware latency. Focus loss clears held keys without recording a final hold duration. No global keyboard hooks or background logging.

The project has not been compiled or run in the creation environment. Verify locally before submission.
