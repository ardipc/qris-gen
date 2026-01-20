//! Modul untuk operasi QRIS (Quick Response Code Indonesian Standard)
//!
//! Modul ini menyediakan struct dan method untuk manipulasi QRIS,
//! termasuk parsing QRIS static, konversi ke dynamic, dan set nominal transaksi.

use crate::{
  crc::calculate_crc,
  error::QrisError,
  tlv::{parse_tlv, serialize_tlv, TLV},
};

/// Struct utama untuk merepresentasikan QRIS
///
/// Struct ini menyimpan data QRIS dalam format TLV (Tag-Length-Value)
/// dan menyediakan method untuk manipulasi QRIS.
///
/// # Contoh
/// ```
/// use qris_gen::Qris;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
///
/// let dynamic_qr = Qris::from_static(static_qr)?
///     .set_dynamic()
///     .amount(100000)?
///     .build();
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Qris {
  /// Vector yang menyimpan semua field QRIS dalam format TLV
  fields: Vec<TLV>,
}

impl Qris {
  /// Membuat instance Qris dari QRIS static
  ///
  /// Method ini mem-parse string QRIS static dan memvalidasi bahwa
  /// tag yang diperlukan ada (terutama tag "01" untuk POI Method).
  /// CRC yang lama akan dihapus karena akan dihitung ulang saat build.
  ///
  /// # Parameter
  /// - `qr`: String QRIS static yang akan di-parse
  ///
  /// # Return
  /// - `Ok(Qris)`: Instance Qris jika berhasil
  /// - `Err(QrisError)`: Error jika parsing gagal atau tag diperlukan tidak ada
  ///
  /// # Error
  /// - `QrisError::InvalidFormat`: Format QRIS tidak valid
  /// - `QrisError::MissingTag("01")`: Tag POI Method tidak ditemukan
  ///
  /// # Contoh
  /// ```
  /// use qris_gen::Qris;
  ///
  /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
  /// let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
  /// let qris = Qris::from_static(static_qr)?;
  /// # Ok(())
  /// # }
  /// ```
  pub fn from_static(qr: &str) -> Result<Self, QrisError> {
    let mut fields = parse_tlv(qr)?;

    // Pastikan ada POI Method (Tag 01)
    // Tag ini wajib ada dalam QRIS dan menentukan apakah static (11) atau dynamic (12)
    if !fields.iter().any(|f| f.tag == "01") {
      return Err(QrisError::MissingTag("01"));
    }

    // Buang CRC lama (Tag 63)
    // CRC akan dihitung ulang saat build()
    fields.retain(|f| f.tag != "63");

    Ok(Self { fields })
  }

  /// Mengkonversi QRIS menjadi mode dynamic
  ///
  /// Method ini mengubah nilai tag "01" (Point of Initiation Method) menjadi "12"
  /// yang menandakan QRIS dynamic. QRIS dynamic memungkinkan untuk set nominal
  /// transaksi.
  ///
  /// Tag "01" values:
  /// - "11": Static QRIS (nominal fixed atau tidak ada)
  /// - "12": Dynamic QRIS (nominal bisa diset)
  ///
  /// # Return
  /// Instance Qris yang sudah diset ke mode dynamic
  ///
  /// # Contoh
  /// ```
  /// use qris_gen::Qris;
  ///
  /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
  /// let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
  /// let qris = Qris::from_static(static_qr)?
  ///     .set_dynamic(); // Konversi ke dynamic
  /// # Ok(())
  /// # }
  /// ```
  pub fn set_dynamic(mut self) -> Self {
    for f in self.fields.iter_mut() {
      if f.tag == "01" {
        f.value = "12".to_string(); // 12 = dynamic
      }
    }
    self
  }

  /// Set nominal transaksi pada QRIS
  ///
  /// Method ini menambahkan atau mengupdate tag "54" (Transaction Amount)
  /// dengan nominal yang diberikan. Tag "54" yang lama (jika ada) akan dihapus
  /// dan diganti dengan nilai baru.
  ///
  /// # Parameter
  /// - `amount`: Nominal transaksi dalam Rupiah (harus > 0)
  ///
  /// # Return
  /// - `Ok(Qris)`: Instance Qris dengan nominal yang sudah diset
  /// - `Err(QrisError::InvalidAmount)`: Jika nominal = 0
  ///
  /// # Error
  /// Akan return error jika nominal yang diberikan adalah 0.
  /// Nominal harus lebih dari 0 untuk transaksi yang valid.
  ///
  /// # Contoh
  /// ```
  /// use qris_gen::Qris;
  ///
  /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
  /// let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
  /// let qris = Qris::from_static(static_qr)?
  ///     .set_dynamic()
  ///     .amount(50000)?; // Set nominal Rp 50.000
  /// # Ok(())
  /// # }
  /// ```
  pub fn amount(mut self, amount: u64) -> Result<Self, QrisError> {
    // Validasi: nominal harus lebih dari 0
    if amount == 0 {
      return Err(QrisError::InvalidAmount);
    }

    // Hapus tag "54" yang lama jika ada
    self.fields.retain(|f| f.tag != "54");

    // Tambahkan tag "54" dengan nominal baru
    self.fields.push(TLV {
      tag: "54".to_string(),
      value: amount.to_string(),
    });

    Ok(self)
  }

  /// Build string QRIS final dengan CRC checksum
  ///
  /// Method ini melakukan serialisasi semua field TLV menjadi string QRIS,
  /// menambahkan tag "63" (CRC) dengan placeholder "6304", kemudian
  /// menghitung CRC-16 checksum dan menambahkannya di akhir.
  ///
  /// # Return
  /// String QRIS lengkap dengan CRC checksum yang valid
  ///
  /// # Format Output
  /// Format QRIS yang dihasilkan:
  /// ```text
  /// {TLV fields...}6304{CRC}
  /// ```
  /// dimana {CRC} adalah 4 digit hexadecimal checksum
  ///
  /// # Contoh
  /// ```
  /// use qris_gen::Qris;
  ///
  /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
  /// let static_qr = "00020101021126610014COM.GO-JEK.WWW...";
  /// let dynamic_qr = Qris::from_static(static_qr)?
  ///     .set_dynamic()
  ///     .amount(75000)?
  ///     .build(); // Hasilkan string QRIS final
  ///
  /// println!("QRIS: {}", dynamic_qr);
  /// // Output akan berupa string QRIS lengkap dengan CRC di akhir
  /// # Ok(())
  /// # }
  /// ```
  pub fn build(self) -> String {
    // Serialize semua field TLV menjadi string
    let mut payload = serialize_tlv(&self.fields);

    // Tambahkan tag CRC (63) dengan length 04 dan placeholder
    payload.push_str("6304");

    // Hitung CRC checksum dari payload
    let crc = calculate_crc(&payload);

    // Gabungkan payload dengan CRC
    payload + &crc
  }
}
