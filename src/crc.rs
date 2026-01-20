//! Modul untuk perhitungan CRC-16 checksum pada QRIS
//!
//! Modul ini mengimplementasikan algoritma CRC-16-CCITT-FALSE yang digunakan
//! untuk validasi integritas data QRIS sesuai standar.

use crc::{Algorithm, Crc};

/// Algoritma CRC-16-CCITT-FALSE
///
/// Spesifikasi:
/// - Width: 16 bit
/// - Polynomial: 0x1021
/// - Initial value: 0xFFFF
/// - Reflect input: false
/// - Reflect output: false
/// - XOR output: 0x0000
/// - Check value: 0x29B1
/// - Residue: 0x0000
///
/// Algoritma ini digunakan sesuai dengan standar QRIS untuk memastikan
/// integritas data dalam string QRIS.
const CRC16_ALGORITHM: Algorithm<u16> = Algorithm {
  width: 16,
  poly: 0x1021,
  init: 0xffff,
  refin: false,
  refout: false,
  xorout: 0x0000,
  check: 0x29b1,
  residue: 0x0000,
};

/// Instance CRC-16 yang digunakan untuk perhitungan checksum
const CRC16: Crc<u16> = Crc::<u16>::new(&CRC16_ALGORITHM);

/// Menghitung CRC-16 checksum dari payload QRIS
///
/// Fungsi ini menghitung checksum CRC-16 dari string payload QRIS dan
/// mengembalikannya dalam format hexadecimal 4 digit uppercase.
///
/// # Parameter
/// - `payload`: String QRIS tanpa CRC (biasanya diakhiri dengan "6304")
///
/// # Return
/// String hexadecimal 4 digit yang merepresentasikan CRC checksum
///
/// # Contoh
/// ```
/// use qris_gen::crc::calculate_crc;
///
/// let payload = "000201010211...6304";
/// let crc = calculate_crc(payload);
/// assert_eq!(crc.len(), 4); // Selalu 4 karakter hex
/// ```
pub fn calculate_crc(payload: &str) -> String {
  let checksum = CRC16.checksum(payload.as_bytes());
  format!("{:04X}", checksum)
}
