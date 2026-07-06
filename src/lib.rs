pub mod error;

pub use error::WeiError;

pub fn crate_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
