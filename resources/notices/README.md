# Third-party components

SnapText source is MIT licensed. Tesseract and the `tessdata_fast` language
models are Apache-2.0 licensed. Their license texts must accompany packaged
copies. Packaging scripts copy the upstream license files into the OCR
resource directory. Windows distribution also contains runtime libraries
from the Tesseract distribution; retain the licenses supplied with it.

Tauri, React and the Rust/npm dependencies retain their own licenses.
See Cargo.lock and package-lock.json for the exact dependency versions.
