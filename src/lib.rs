//! rust-template: replace this with one line on what the crate does.
//!
//! The library holds the logic and the binary in `main.rs` only parses arguments and prints, so tests call the
//! library directly.

use std::fmt;

/// What [`greet`] says before the name.
pub const GREETING: &str = "Hello";

/// Why [`greet`] refused a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GreetError {
    /// The name was empty or only whitespace.
    EmptyName,
}

impl fmt::Display for GreetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => f.write_str("a name is required"),
        }
    }
}

impl std::error::Error for GreetError {}

/// Greets someone by name, ignoring surrounding whitespace.
///
/// # Errors
///
/// Returns [`GreetError::EmptyName`] if the name is empty or only whitespace.
pub fn greet(name: &str) -> Result<String, GreetError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(GreetError::EmptyName);
    }
    Ok(format!("{GREETING}, {name}."))
}
