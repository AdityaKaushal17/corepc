// An explicit version of Electrs must be selected by enabling some feature.
// We check this here instead of in `lib.rs` because this file is included in `build.rs`.
#[cfg(not(feature = "electrs_0_8_10"))] // Remember: later version features enable earlier ones.
compile_error!("enable a feature in order to select the version of Electrs to use");

#[cfg(target_os = "macos")]
const OS: &str = "macos";

#[cfg(target_os = "linux")]
const OS: &str = "linux";

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const OS: &str = "undefined";

#[cfg(feature = "electrs_0_10_6")]
const VERSION: &str = "v0.10.6";

#[cfg(all(feature = "electrs_0_9_11", not(feature = "electrs_0_10_6")))]
const VERSION: &str = "v0.9.11";

#[cfg(all(feature = "electrs_0_9_1", not(feature = "electrs_0_9_11")))]
const VERSION: &str = "v0.9.1";

#[cfg(all(feature = "electrs_0_8_10", not(feature = "electrs_0_9_1")))]
const VERSION: &str = "v0.8.10";

/// This is meaningless but we need it otherwise we can't get far enough into
/// the build process to trigger the `compile_error!`.
#[cfg(not(feature = "electrs_0_8_10"))] // Remember: later version features enable earlier ones.
const VERSION: &str = "never-used";

pub fn electrs_name() -> String { format!("electrs_{}_{}", OS, VERSION) }
