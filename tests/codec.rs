#[path = "../src/codec.rs"]
mod codec;

use codec::{decode, encode, DecodeError};

#[test]
fn encodes_standard_with_padding() {
    assert_eq!(encode(b"hello", false), "aGVsbG8=");
}

#[test]
fn encodes_url_safe_without_padding() {
    assert_eq!(encode(&[0xfb, 0xff], true), "-_8");
}

#[test]
fn decodes_both_alphabets() {
    assert_eq!(decode("-_8").unwrap(), vec![0xfb, 0xff]);
    assert_eq!(decode("+/8=").unwrap(), vec![0xfb, 0xff]);
}

#[test]
fn decodes_unpadded_standard() {
    assert_eq!(decode("aGVsbG8").unwrap(), b"hello");
}

#[test]
fn rejects_invalid_character() {
    assert_eq!(decode("a$c="), Err(DecodeError::InvalidCharacter('$')));
}

#[test]
fn rejects_excess_padding() {
    assert_eq!(decode("a==="), Err(DecodeError::InvalidPadding));
}
