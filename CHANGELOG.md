# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2024-01-XX

### Added
- ✨ Parsing QRIS static menggunakan format TLV (Tag-Length-Value)
- ✨ Konversi QRIS static ke QRIS dynamic
- ✨ Set nominal transaksi pada QRIS dynamic
- ✨ Generate QR code image dalam format PNG
- ✨ Encoding QR code ke base64 untuk kemudahan penggunaan di web
- ✨ Support custom size untuk QR code image
- ✨ Perhitungan CRC-16 checksum sesuai standar QRIS
- ✨ Validasi format QRIS dan tag yang diperlukan
- ✨ Error handling yang comprehensive dengan `thiserror`
- 📚 Dokumentasi lengkap dalam bahasa Indonesia
- 📚 README.md dengan contoh penggunaan
- 📚 Doc comments pada semua public API
- ⚖️ MIT License

### Features

#### Core QRIS
- Struct `Qris` untuk manipulasi QRIS
- Method `from_static()` untuk parsing QRIS static
- Method `set_dynamic()` untuk konversi ke dynamic
- Method `amount()` untuk set nominal transaksi
- Method `build()` untuk generate QRIS final dengan CRC

#### QR Code Generation
- Function `generate_qr_base64()` untuk QR code ukuran default
- Function `generate_qr_base64_with_size()` untuk QR code ukuran custom

#### Error Handling
- `QrisError::InvalidFormat` - Format QRIS tidak valid
- `QrisError::MissingTag` - Tag yang diperlukan tidak ditemukan
- `QrisError::InvalidAmount` - Nominal tidak valid
- `QrisError::QrCodeError` - Error dari QR code generation
- `QrisError::ImageError` - Error dari image processing

#### Dependencies
- `crc` v3 - Untuk perhitungan CRC-16 checksum
- `qrcode` v0.14 - Untuk generate QR code
- `image` v0.25 - Untuk image processing
- `base64` v0.22 - Untuk base64 encoding
- `thiserror` v1 - Untuk error handling

### Technical Details
- Implementasi algoritma CRC-16-CCITT-FALSE
- TLV parser untuk format QRIS
- Support untuk tag QRIS standar (01, 54, 63, dll)
- Validasi integritas data dengan CRC checksum

### Documentation
- Module-level documentation untuk semua module
- Doc comments lengkap dalam bahasa Indonesia
- Contoh penggunaan di setiap public function
- README dengan installation guide dan usage examples

---

## Release Notes

### Version 0.1.0 - Initial Release

Ini adalah release pertama dari library `qris-gen`. Library ini menyediakan
tools untuk developer Indonesia yang ingin mengintegrasikan QRIS payment
dalam aplikasi mereka.

**Fitur Utama:**
- Parse dan manipulasi QRIS
- Generate QR code image
- Base64 encoding untuk web integration
- Full documentation dalam bahasa Indonesia

**Use Cases:**
- Payment gateway integration
- E-commerce checkout
- Point of Sale (POS) systems
- Digital wallet applications
- Invoice generation with QR code

**Tested with:**
- Rust 1.56+
- QRIS Standard sesuai spesifikasi Bank Indonesia

---

[Unreleased]: https://github.com/yourusername/qris-gen/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yourusername/qris-gen/releases/tag/v0.1.0