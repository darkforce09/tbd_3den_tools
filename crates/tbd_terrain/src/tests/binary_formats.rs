use crate::formats::lzo1x_decompress_safe;

#[test]
fn lzo1x_rejects_empty_and_decodes_literal_stream() {
    let mut out = [0_u8; 32];
    assert!(lzo1x_decompress_safe(&[], &mut out).is_err());

    // First-run literal count 4 (17 + 4 = 21), followed by 4 bytes, then M16 end-of-stream marker (0x11, 0x00, 0x00).
    let compressed = [21_u8, b'T', b'B', b'D', b'3', 0x11, 0x00, 0x00];
    let (written, consumed) = lzo1x_decompress_safe(&compressed, &mut out).unwrap();
    assert_eq!(written, 4);
    assert_eq!(consumed, compressed.len());
    assert_eq!(&out[..4], b"TBD3");
}
