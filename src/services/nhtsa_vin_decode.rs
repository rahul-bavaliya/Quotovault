pub mod client;
pub mod models;

pub use client::{NhtsaError, decode_vin};
pub use models::{DecodedVinRecord, VinDecodeResult};
