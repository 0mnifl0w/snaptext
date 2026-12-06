use anyhow::{bail, ensure, Context, Result};
use image::DynamicImage;
use std::{
    fs::File,
    path::PathBuf,
    process::{Command, Stdio},
    time::Duration,
};
use wait_timeout::ChildExt;

pub struct Ocr {
    executable: PathBuf,
    tessdata: Option<PathBuf>,
    timeout: Duration,
}

// Tauri resolves Windows resource paths using verbatim syntax. Tesseract's
// C runtime does not reliably open those paths, although Rust can stat them.
fn engine_path(path: &std::path::Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        let prefix: Vec<u16> = r"\\?\".encode_utf16().collect();
        let unc: Vec<u16> = r"\\?\UNC\".encode_utf16().collect();
        if units.starts_with(&unc) {
            let plain: Vec<u16> = r"\\"
                .encode_utf16()
                .chain(units[unc.len()..].iter().copied())
                .collect();
            return std::ffi::OsString::from_wide(&plain).into();
        }
        if units.starts_with(&prefix) {
            return std::ffi::OsString::from_wide(&units[prefix.len()..]).into();
        }
    }
    path.to_owned()
}

impl Ocr {
    pub fn new(executable: PathBuf, tessdata: Option<PathBuf>, timeout: Duration) -> Self {
        Self {
            executable: engine_path(&executable),
            tessdata: tessdata.map(|path| engine_path(&path)),
            timeout,
        }
    }

    pub fn recognize(&self, image: &DynamicImage) -> Result<String> {
        let prepared = crate::image_ops::prepare(image)?;
        if let Some(path) = &self.tessdata {
            for language in ["rus", "eng"] {
                ensure!(
                    path.join(format!("{language}.traineddata")).is_file(),
                    "Tesseract model missing: {language}"
                );
            }
        }
        let temp = tempfile::tempdir()?;
        let input = temp.path().join("input.png");
        let output = temp.path().join("result");
        let errors = temp.path().join("stderr.txt");
        prepared.save(&input)?;
        let mut command = Command::new(&self.executable);
        #[cfg(target_os = "linux")]
        if self.executable.is_absolute() {
            if let Some(directory) = self.executable.parent() {
                let mut paths = vec![directory.to_path_buf()];
                if let Some(existing) = std::env::var_os("LD_LIBRARY_PATH") {
                    paths.extend(std::env::split_paths(&existing));
                }
                command.env("LD_LIBRARY_PATH", std::env::join_paths(paths)?);
            }
        }
        command
            .arg(engine_path(&input))
            .arg(engine_path(&output))
            .args(["-l", "rus+eng", "--psm", "6"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(File::create(&errors)?);
        if let Some(path) = &self.tessdata {
            command.arg("--tessdata-dir").arg(path);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command.spawn().context(
            "Cannot start Tesseract; install the OCR runtime or check its configured path",
        )?;
        let status = match child.wait_timeout(self.timeout)? {
            Some(status) => status,
            None => {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Tesseract recognition timed out");
            }
        };
        ensure!(
            status.success(),
            "Tesseract failed: {}",
            std::fs::read_to_string(errors)
                .unwrap_or_default()
                .chars()
                .take(2000)
                .collect::<String>()
        );
        let text_path = output.with_extension("txt");
        ensure!(
            std::fs::metadata(&text_path)?.len() <= 8_000_000,
            "OCR output too large"
        );
        Ok(std::fs::read_to_string(text_path)?
            .replace("\r\n", "\n")
            .trim()
            .to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn external_engine_paths_drop_verbatim_prefix_and_preserve_unc() {
        assert_eq!(
            engine_path(std::path::Path::new(r"\\?\C:\Snap Text\tessdata")),
            PathBuf::from(r"C:\Snap Text\tessdata")
        );
        assert_eq!(
            engine_path(std::path::Path::new(r"\\?\UNC\server\share\models")),
            PathBuf::from(r"\\server\share\models")
        );
    }

    #[test]
    fn missing_model_is_reported_before_engine_launch() {
        let directory = tempfile::tempdir().unwrap();
        let engine = Ocr::new(
            "nonexistent-engine".into(),
            Some(directory.path().to_owned()),
            Duration::from_secs(1),
        );
        let error = engine.recognize(&DynamicImage::new_rgb8(4, 4)).unwrap_err();
        assert!(error.to_string().contains("model missing: rus"));
    }
}
