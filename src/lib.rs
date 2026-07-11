pub mod error;
mod format;

pub use error::WeiError;
pub use format::{format_wei, parse_wei, WEI_PER_ETHER};

pub fn crate_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
