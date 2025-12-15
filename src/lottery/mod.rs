pub mod fetcher;
pub mod megasena;
pub mod statistics;

#[cfg(test)]
mod tests;

pub use fetcher::*;
pub use megasena::*;
pub use statistics::*;

