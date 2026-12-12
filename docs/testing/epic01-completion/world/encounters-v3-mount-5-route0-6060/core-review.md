The main thread was in process exit handlers at the crash snapshot: libc/NVIDIA GLX teardown → __run_exit_handlers → exit → std::process::exit → road_dash::main. It was not visibly executing an App gameplay/update schedule. No App::drop frame is shown.

The crashing worker was inside NVIDIA620.70.06, reached through wgpu Vulkan render-pipeline creation and Bevy0.20.1 PipelineCache asynchronous compilation. Installed source permits this task on AsyncComputeTaskPool. Thus the two bounded stacks establish process-exit/compile overlap; they do not establish which component caused the invalid access, a driver bug, or a cancellation defect.

Only requested threads2510947 and2510953 are retained in core-review.json (26and24frames). No core binary, environment, machine identifier or unrelated thread dump is copied. Report/PNG output does not erase SIGSEGV or establish a clean native pass. No reproduction or code change was performed.
