//! Modul untuk parsing dan serialisasi TLV (Tag-Length-Value) pada QRIS
//!
//! QRIS menggunakan format TLV untuk menyimpan data, dimana:
//! - Tag: 2 digit kode identifier
//! - Length: 2 digit panjang value
//! - Value: Data aktual sesuai panjang yang ditentukan

use crate::error::QrisError;

/// Struktur data TLV (Tag-Length-Value)
///
/// Merepresentasikan satu entry dalam format QRIS.
///
/// # Contoh
/// Untuk string QRIS "010212", akan di-parse menjadi:
/// - tag: "01"
/// - value: "12"
/// (length 02 sudah implicit dalam panjang value)
#[derive(Debug, Clone)]
pub struct TLV {
  /// Tag identifier (2 digit)
  ///
  /// Contoh tag umum:
  /// - "01": Point of Initiation Method
  /// - "54": Transaction Amount
  /// - "63": CRC
  pub tag: String,

  /// Value/data dari tag
  ///
  /// Panjang value ditentukan oleh length field dalam string QRIS asli
  pub value: String,
}

/// Parse string QRIS menjadi vector of TLV
///
/// Fungsi ini mem-parse string QRIS yang mengikuti format TLV:
/// - 2 digit untuk tag
/// - 2 digit untuk length
/// - N karakter untuk value (sesuai length)
///
/// # Parameter
/// - `input`: String QRIS yang akan di-parse
///
/// # Return
/// - `Ok(Vec<TLV>)`: Vector berisi semua TLV yang berhasil di-parse
/// - `Err(QrisError::InvalidFormat)`: Jika format tidak valid
///
/// # Error
/// Akan return error jika:
/// - Length tidak bisa di-parse menjadi number
/// - Panjang value tidak sesuai dengan length yang ditentukan
/// - String input terlalu pendek
///
/// # Contoh
/// ```
/// use qris_gen::tlv::parse_tlv;
///
/// let qris = "010212540350000";
/// let tlvs = parse_tlv(qris).unwrap();
/// assert_eq!(tlvs.len(), 2);
/// assert_eq!(tlvs[0].tag, "01");
/// assert_eq!(tlvs[0].value, "12");
/// ```
pub fn parse_tlv(input: &str) -> Result<Vec<TLV>, QrisError> {
  let mut i = 0;
  let mut result = Vec::new();

  // Loop selama masih ada data yang cukup untuk dibaca (minimal 4 karakter untuk tag+length)
  while i + 4 <= input.len() {
    // Baca 2 digit tag
    let tag = &input[i..i + 2];

    // Baca 2 digit length dan parse ke number
    let len: usize = input[i + 2..i + 4]
      .parse()
      .map_err(|_| QrisError::InvalidFormat)?;

    // Hitung posisi akhir value
    let end = i + 4 + len;

    // Validasi: pastikan tidak melebihi panjang input
    if end > input.len() {
      return Err(QrisError::InvalidFormat);
    }

    // Baca value sesuai length
    let value = &input[i + 4..end];

    // Simpan TLV ke result
    result.push(TLV {
      tag: tag.to_string(),
      value: value.to_string(),
    });

    // Pindah ke TLV berikutnya
    i = end;
  }

  Ok(result)
}

/// Serialize vector of TLV menjadi string QRIS
///
/// Fungsi ini mengkonversi vector of TLV kembali menjadi format string QRIS
/// dengan format Tag-Length-Value.
///
/// # Parameter
/// - `fields`: Slice of TLV yang akan di-serialize
///
/// # Return
/// String QRIS hasil serialisasi (tanpa CRC)
///
/// # Format Output
/// Setiap TLV akan di-format sebagai: `{tag}{length:02}{value}`
/// - tag: 2 digit
/// - length: 2 digit (dengan leading zero jika perlu)
/// - value: string value
///
/// # Contoh
/// ```
/// use qris_gen::tlv::{TLV, serialize_tlv};
///
/// let tlvs = vec![
///     TLV { tag: "01".to_string(), value: "12".to_string() },
///     TLV { tag: "54".to_string(), value: "50000".to_string() },
/// ];
/// let qris = serialize_tlv(&tlvs);
/// assert_eq!(qris, "01021254055000");
/// //                 01 02 12 54 05 50000
/// //                 ^^ ^^ ^^ ^^ ^^ ^^^^^
/// //                 |  |  |  |  |  value
/// //                 |  |  |  |  length (5)
/// //                 |  |  |  tag
/// //                 |  |  value
/// //                 |  length (2)
/// //                 tag
/// ```
pub fn serialize_tlv(fields: &[TLV]) -> String {
  fields
    .iter()
    .map(|f| format!("{}{:02}{}", f.tag, f.value.len(), f.value))
    .collect()
}
