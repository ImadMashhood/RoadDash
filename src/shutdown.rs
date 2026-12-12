//! Shared graphical-runner boundary; simulation and fixture acceptance are untouched.
use bevy::app::{App, AppExit};

/// Run a graphical app and preserve its exit status after bounded native cleanup.
///
/// The native fifteen-second fence covers tracked PipelineCache producers and
/// asynchronous creation futures/results, not all GPU work or external resources.
/// Pending lifetimes remain an explicit shutdown failure. Wasm never blocks here.
pub fn run_app(mut app: App) -> AppExit {
    let status = app.run();
    // App::run transfers the real app into its runner and replaces this value
    // with App::empty. Explicitly drop that remainder before the native fence.
    drop(app);
    #[cfg(target_arch = "wasm32")]
    {
        status
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use bevy::render::render_resource::{
            PipelineCreationShutdown, wait_for_pipeline_creation_shutdown,
        };
        match wait_for_pipeline_creation_shutdown(std::time::Duration::from_secs(15)) {
            PipelineCreationShutdown::Complete => status,
            PipelineCreationShutdown::Pending {
                live_producers,
                live_jobs,
            } => {
                eprintln!(
                    "ROADDASH_PIPELINE_SHUTDOWN incomplete/not-quiescent producers={live_producers} jobs={live_jobs}"
                );
                // Preserve an existing native fixture failure, including its code.
                // A successful experiment with incomplete shutdown is not clean.
                if status.is_error() {
                    status
                } else {
                    AppExit::error()
                }
            }
        }
    }
}
