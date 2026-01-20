//! # qris-gen
//!
//! Library Rust untuk generate QRIS (Quick Response Code Indonesian Standard) dinamis
//! dengan nominal custom dan generate gambar QR code.
//!
//! ## Fitur
//!
//! - Parse QRIS static
//! - Konversi QRIS static ke dynamic
//! - Set nominal transaksi
//! - Generate gambar QR code (format PNG)
//! - Encoding base64 untuk gambar QR code
//! - Support ukuran QR code custom
//!
//! ## Contoh Penggunaan
//!
//! ```rust
//! use qris_gen::{Qris, generate_qr_base64};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! // QRIS static dari merchant
//! let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
//!
//! // Generate QRIS dynamic dengan nominal
//! let dynamic_qr = Qris::from_static(static_qr)?
//!     .set_dynamic()
//!     .amount(50000)?  // Set nominal Rp 50.000
//!     .build();
//!
//! // Generate QR code image sebagai base64
//! let qr_image = generate_qr_base64(&dynamic_qr)?;
//! # Ok(())
//! # }
//! ```

pub mod crc;
pub mod error;
pub mod qr_image;
pub mod qris;
pub mod tlv;

pub use error::QrisError;
pub use qr_image::{generate_qr_base64, generate_qr_base64_with_size};
pub use qris::Qris;
