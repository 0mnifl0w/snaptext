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

impl Ocr {
    pub fn new(executable: PathBuf, tessdata: Option<PathBuf>, timeout: Duration) -> Self {
        Self {
            executable,
            tessdata,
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
            .arg(&input)
            .arg(&output)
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
