pub use self::ccd_solver::CCDSolver;
pub(crate) use self::sweeps::shape_never_ccd_swept;

mod ccd_solver;
mod sweeps;

#[cfg(all(
    feature = "std",
    feature = "dim3",
    feature = "f32",
    target_arch = "x86_64",
    target_feature = "sse2",
    not(target_feature = "fma"),
    not(feature = "enhanced-determinism")
))]
mod band_certificate;

#[cfg(all(
    feature = "std",
    feature = "dim3",
    feature = "f32",
    target_arch = "x86_64",
    target_feature = "sse2",
    not(target_feature = "fma"),
    not(feature = "enhanced-determinism")
))]
pub use sweeps::private_buffer_certificate_coverage;
