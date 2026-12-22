//! Rustoke's phone remote. All state and behaviour lives here; React only draws.

mod api;
mod browser;
mod model;
mod remote;
mod text;
mod view;

pub use remote::Remote;

#[cfg(test)]
mod tests;
