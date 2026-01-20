use qris_gen::{generate_qr_base64, Qris};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let static_qr = "00020101021126610014COM.GO-JEK.WWW01189360091430525747800210G0525747800303UMI51440014ID.CO.QRIS.WWW0215ID10264726320860303UMI5204549953033605802ID5920Titip Biyung, Grosir6008SURABAYA61056024562070703A016304091D";

  let dynamic_qr = Qris::from_static(static_qr)?
    .set_dynamic()
    .amount(320)?
    .build();

  println!("QRIS String:");
  println!("{}\n", dynamic_qr);

  let qr_base64 = generate_qr_base64(&dynamic_qr)?;
  println!("QR Code Base64 (default size):");
  println!("data:image/png;base64,{}", qr_base64);

  // let qr_base64_large = generate_qr_base64_with_size(&dynamic_qr, 512)?;
  // println!("QR Code Base64 (512x512):");
  // println!("{}", qr_base64_large);

  Ok(())
}
