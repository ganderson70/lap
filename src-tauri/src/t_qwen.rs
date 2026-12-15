use crate::t_raw_display::RawDisplayOptions;
use crate::t_sqlite::{AFile, AThumb};
use std::{path::PathBuf, process::Stdio, time::Duration};
use tokio::{io::AsyncWriteExt, process::Command, sync::Semaphore, time::timeout};

static INFERENCE: Semaphore = Semaphore::const_new(1);

fn runtime_dir() -> Result<PathBuf, String> {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return Err("Local Qwen requires an Apple silicon Mac.".into());
    }
    let dir = crate::t_config::get_app_data_dir()?.join("qwen");
    if !dir.join("venv/bin/python").is_file()
        || !dir.join("model/config.json").is_file()
        || !dir.join("model/model.safetensors").is_file()
    {
        return Err("The local Qwen runtime is unavailable.".into());
    }
    Ok(dir)
}

#[tauri::command]
pub fn qwen_keywords_available() -> bool {
    runtime_dir().is_ok()
}

#[tauri::command]
pub async fn generate_qwen_keywords(
    library_id: String,
    file_id: i64,
    raw_display_options: RawDisplayOptions,
) -> Result<Vec<String>, String> {
    let runtime = runtime_dir()?;
    let _permit = INFERENCE
        .try_acquire()
        .map_err(|_| "Qwen is already analyzing a photo.")?;
    let preview = tauri::async_runtime::spawn_blocking(move || {
        crate::t_cmds::with_current_library(&library_id, || {
            let file = AFile::get_file_info(file_id)?.ok_or("Photo not found.")?;
            let file_type = file
                .file_type
                .filter(|kind| matches!(kind, 1 | 3))
                .ok_or("Select a photo to generate keywords.")?;
            let path = file
                .file_path
                .as_deref()
                .ok_or("Photo path is unavailable.")?;
            AThumb::get_or_create_thumb(
                file_id,
                path,
                file_type,
                file.e_orientation.unwrap_or(1) as i32,
                1280,
                raw_display_options,
                false,
                None,
                None,
                true,
            )?
            .filter(|thumb| thumb.error_code == 0)
            .and_then(|thumb| thumb.thumb_data)
            .ok_or_else(|| "No local photo preview is available.".into())
        })
    })
    .await
    .map_err(|e| e.to_string())??;

    timeout(Duration::from_secs(90), async {
        let mut child = Command::new(runtime.join("venv/bin/python"))
            .arg("-I")
            .arg("-c")
            .arg(include_str!("qwen_keywords.py"))
            .arg(runtime.join("model"))
            .env("HF_HUB_OFFLINE", "1")
            .env("TRANSFORMERS_OFFLINE", "1")
            .env("HF_HUB_DISABLE_TELEMETRY", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("Could not start local Qwen: {e}"))?;
        let mut input = child.stdin.take().ok_or("Could not open Qwen input.")?;
        let (sent, output) = tokio::join!(
            async move { input.write_all(&preview).await },
            child.wait_with_output()
        );
        let output = output.map_err(|e| format!("Could not read Qwen output: {e}"))?;
        if !output.status.success() {
            eprintln!(
                "Local Qwen failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return Err("Local Qwen could not analyze this photo.".into());
        }
        sent.map_err(|e| format!("Could not pass the preview to Qwen: {e}"))?;
        let terms: Vec<String> = serde_json::from_slice(&output.stdout)
            .map_err(|_| "Local Qwen returned unreadable keywords.")?;
        let mut unique = Vec::new();
        for name in terms {
            let name = name.trim().to_lowercase();
            if crate::t_tags::validate_name(&name).is_ok()
                && name.chars().count() <= 60
                && !name.chars().any(char::is_control)
                && !unique.contains(&name)
            {
                unique.push(name);
                if unique.len() == 6 {
                    break;
                }
            }
        }
        Ok(unique)
    })
    .await
    .map_err(|_| "Local Qwen timed out.")?
}
