//! A Rust implementation of [BudouX](https://github.com/google/budoux), a
//! machine learning based line break organizer.
//!
//! The language models are embedded at compile time as perfect hash maps, so
//! there is no dictionary to load at runtime.
//!
//! Start from [`Parser`]: build one with a bundled model (for example
//! [`Parser::japanese_parser`]) or with your own via [`Parser::new`], then call
//! [`Parser::parse`] to get the chunks as a `Vec` (requires the `alloc` or
//! `std` feature), or [`Parser::parse_with`] to receive them through a callback
//! without allocating.
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#[cfg(feature = "alloc")]
extern crate alloc;

mod model;
pub use model::{Model, ScoreMap};
#[cfg(feature = "ja")]
mod model_ja;
#[cfg(feature = "ja_knbc")]
mod model_ja_knbc;
#[cfg(feature = "ja_v0_6")]
mod model_ja_v0_6;
#[cfg(feature = "ja_word")]
mod model_ja_word;
#[cfg(feature = "th")]
mod model_th;
#[cfg(feature = "th_v0_6")]
mod model_th_v0_6;
#[cfg(feature = "zh_hans")]
mod model_zh_hans;
#[cfg(feature = "zh_hans_v0_6")]
mod model_zh_hans_v0_6;
#[cfg(feature = "zh_hant")]
mod model_zh_hant;
#[cfg(feature = "zh_hant_v0_6")]
mod model_zh_hant_v0_6;

mod parser;
pub use parser::Parser;
