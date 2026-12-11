#[path = "../src/codec.rs"]
mod codec;

use codec::{decode, DecodeError};

#[test]
fn rejects_padding_inside_body() {
    assert_eq!(decode("a=Gc"), Err(DecodeError::InvalidPadding));
}

#[test]
fn rejects_wrong_padding_count() {
    assert_eq!(decode("aGVsbG8=="), Err(DecodeError::InvalidPadding));
}

#[test]
fn rejects_trailing_bits() {
    assert_eq!(decode("aGVsbG9"), Err(DecodeError::TrailingBits));
}

#[test]
fn accepts_url_safe_unpadded() {
    assert_eq!(decode("-_8").unwrap(), vec![0xfb, 0xff]);
}
