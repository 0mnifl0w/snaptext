# Verification record

Environment: Windows x64, Node.js 22.22.2, Rust 1.94.1, Tesseract
5.4.0.20240606, tessdata_fast 4.1.0 rus/eng. Date: 2026-12-07.

Completed locally:

- Rust core: 3 unit tests and 6 integration tests passed.
- Required external-engine integration: bilingual OCR fixture and process
  timeout tests passed with the packaged runtime (2 tests).
- Frontend: 5 tests passed, including HiDPI/reversed selection, undo/redo
  and stale OCR result rejection.
- TypeScript checking and Vite production build passed.
- Rust core clippy with all targets and warnings denied passed.
- Windows Tauri `cargo check` passed, including native PNG save dialog.
- A Windows debug executable was produced by `tauri build --debug --no-bundle`
  at `src-tauri/target/debug/snaptext.exe`; installer runtime checks remain separate.
- Linux packaging shell script syntax checked with Git Bash.
- npm dependency audit reported zero vulnerabilities after updating tooling.

Repeat verification: 9 core tests, 5 frontend tests, clippy, formatting,
Windows desktop checking and production frontend build passed. A concurrent
run hit the OCR test's 30-second timeout; a sequential rerun outside the
sandbox passed both OCR tests in 26.42 seconds. OCR performance on this host
is variable; the application retains its 45-second timeout.

Not claimed by these checks:

- Linux runtime, portal dialogs/global shortcuts and AppImage execution.
- Multiple monitors/HiDPI screen capture, tray on specific desktop environments.
- Installation of MSI/NSIS/DEB/AppImage and unsigned-installer behavior.

GitHub Actions checks both Windows/Linux desktop compilation. Release builds
are published as drafts for installation validation before public release.
