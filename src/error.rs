//! Modul untuk error handling dalam library qris-gen

use thiserror::Error;

/// Enum untuk semua jenis error yang mungkin terjadi dalam library qris-gen
#[derive(Debug, Error)]
pub enum QrisError {
  /// Error ketika format QRIS tidak valid atau rusak
  #[error("Format QRIS tidak valid")]
  InvalidFormat,

  /// Error ketika tag yang diperlukan tidak ditemukan dalam QRIS
  ///
  /// # Parameter
  /// - Tag ID yang hilang (contoh: "01" untuk POI Method)
  #[error("Tag yang diperlukan tidak ditemukan: {0}")]
  MissingTag(&'static str),

  /// Error ketika nominal yang diberikan tidak valid
  ///
  /// Nominal harus lebih besar dari 0
  #[error("Nominal tidak valid (harus lebih dari 0)")]
  InvalidAmount,

  /// Error dari library qrcode ketika generate QR code gagal
  #[error("Error saat generate QR code: {0}")]
  QrCodeError(#[from] qrcode::types::QrError),

  /// Error dari library image ketika processing image gagal
  #[error("Error saat processing image: {0}")]
  ImageError(#[from] image::ImageError),
}
