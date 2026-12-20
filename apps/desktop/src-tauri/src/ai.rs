//! AI assistant jobs for the desktop edition: the same `ai::Job` the web worker runs, fed
//! from the project's audio folder and run off the UI thread.

use ai::{Job, JobRequest, JobResult};
use project::Project;
use tauri::AppHandle;

/// Runs an assistant request on the project as the UI has it now (it may be unsaved; its
/// audio files are already in the project folder).
#[tauri::command]
pub async fn ai_run(
    app: AppHandle,
    project: Project,
    request: JobRequest,
) -> Result<JobResult, String> {
    let files: Vec<(u32, std::path::PathBuf, String)> = project
        .sources
        .iter()
        .map(|s| {
            crate::storage::project_file_path(&app, &project.id, &s.file)
                .map(|path| (s.id, path, s.file.clone()))
        })
        .collect::<Result<_, _>>()?;
    tauri::async_runtime::spawn_blocking(move || {
        let rate = project.sample_rate;
        let mut job = Job::new(project, request)?;
        // One source at a time: decoded, cropped to what the job needs, then dropped.
        for source in job.missing_sources() {
            let (_, path, name) = files
                .iter()
                .find(|(id, ..)| *id == source.id)
                .ok_or("source file missing")?;
            let bytes = std::fs::read(path).map_err(|e| format!("{name}: {e}"))?;
            let ext = media::extension_hint(name);
            let imported =
                media::import(bytes, ext.as_deref(), rate).map_err(|e| format!("{name}: {e}"))?;
            job.add_source(source.id, imported.channels)?;
        }
        job.run()
    })
    .await
    .map_err(|e| e.to_string())?
}
