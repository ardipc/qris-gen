//! Modul untuk generate gambar QR code dari string QRIS
//!
//! Modul ini menyediakan fungsi untuk membuat gambar QR code dari string QRIS
//! dan mengencodenya ke format base64 untuk kemudahan penggunaan di web.

use crate::error::QrisError;
use base64::{engine::general_purpose, Engine as _};
use image::{DynamicImage, Luma};
use qrcode::QrCode;
use std::io::Cursor;

/// Generate QR code image dari string dan encode ke base64
///
/// Fungsi ini membuat QR code dari string QRIS dengan ukuran default,
/// kemudian mengconvert ke format PNG dan encode ke base64.
///
/// Ukuran QR code yang dihasilkan akan otomatis disesuaikan dengan
/// kompleksitas data.
///
/// # Parameter
/// - `data`: String QRIS yang akan diconvert menjadi QR code
///
/// # Return
/// - `Ok(String)`: String base64 dari gambar QR code PNG
/// - `Err(QrisError)`: Error jika generate QR code atau processing image gagal
///
/// # Error
/// - `QrisError::QrCodeError`: Jika data tidak bisa diconvert ke QR code
/// - `QrisError::ImageError`: Jika terjadi error saat processing image
///
/// # Contoh
/// ```
/// use qris_gen::generate_qr_base64;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let qris = "00020101021226610014COM.GO-JEK.WWW...";
/// let qr_base64 = generate_qr_base64(qris)?;
///
/// // Gunakan di HTML
/// // <img src="data:image/png;base64,{qr_base64}" />
/// # Ok(())
/// # }
/// ```
pub fn generate_qr_base64(data: &str) -> Result<String, QrisError> {
  // Buat QR code dari data
  let code = QrCode::new(data.as_bytes())?;

  // Render QR code menjadi image grayscale
  let image = code.render::<Luma<u8>>().build();

  // Convert ke DynamicImage untuk processing lebih lanjut
  let dynamic_image = DynamicImage::ImageLuma8(image);

  // Buffer untuk menyimpan image dalam format PNG
  let mut buffer = Cursor::new(Vec::new());

  // Write image ke buffer dalam format PNG
  dynamic_image.write_to(&mut buffer, image::ImageFormat::Png)?;

  // Encode buffer ke base64
  let base64_string = general_purpose::STANDARD.encode(buffer.into_inner());

  Ok(base64_string)
}

/// Generate QR code image dengan ukuran custom dan encode ke base64
///
/// Fungsi ini membuat QR code dari string QRIS dengan ukuran yang ditentukan,
/// kemudian mengconvert ke format PNG dan encode ke base64.
///
/// Ukuran yang diberikan adalah minimum dimensions. QR code yang dihasilkan
/// akan memiliki ukuran minimal sesuai parameter yang diberikan.
///
/// # Parameter
/// - `data`: String QRIS yang akan diconvert menjadi QR code
/// - `size`: Ukuran minimum untuk QR code (dalam pixel, untuk width dan height)
///
/// # Return
/// - `Ok(String)`: String base64 dari gambar QR code PNG
/// - `Err(QrisError)`: Error jika generate QR code atau processing image gagal
///
/// # Error
/// - `QrisError::QrCodeError`: Jika data tidak bisa diconvert ke QR code
/// - `QrisError::ImageError`: Jika terjadi error saat processing image
///
/// # Rekomendasi Ukuran
/// - 256x256: Untuk tampilan kecil/thumbnail
/// - 512x512: Untuk tampilan normal di web/mobile
/// - 1024x1024: Untuk tampilan besar atau print
///
/// # Contoh
/// ```
/// use qris_gen::generate_qr_base64_with_size;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let qris = "00020101021226610014COM.GO-JEK.WWW...";
///
/// // Generate QR code ukuran 512x512
/// let qr_base64 = generate_qr_base64_with_size(qris, 512)?;
///
/// // Gunakan di HTML
/// // <img src="data:image/png;base64,{qr_base64}" alt="QR Code" />
/// # Ok(())
/// # }
/// ```
pub fn generate_qr_base64_with_size(data: &str, size: u32) -> Result<String, QrisError> {
  // Buat QR code dari data
  let code = QrCode::new(data.as_bytes())?;

  // Render QR code menjadi image grayscale dengan minimum size yang ditentukan
  let image = code.render::<Luma<u8>>().min_dimensions(size, size).build();

  // Convert ke DynamicImage untuk processing lebih lanjut
  let dynamic_image = DynamicImage::ImageLuma8(image);

  // Buffer untuk menyimpan image dalam format PNG
  let mut buffer = Cursor::new(Vec::new());

  // Write image ke buffer dalam format PNG
  dynamic_image.write_to(&mut buffer, image::ImageFormat::Png)?;

  // Encode buffer ke base64
  let base64_string = general_purpose::STANDARD.encode(buffer.into_inner());

  Ok(base64_string)
}
