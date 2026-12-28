pub const SKIPPED_NAMES: [&str; 3] = ["node_modules", ".git", ".DS_Store"];

pub const DEV_OUT: &str = ".pragma/dev";
#[allow(dead_code)] // build.rs includes this file
pub const TEST_OUT: &str = ".pragma/dev/test";
