# b64url

URL-safe Base64 codec. Rust std only, no dependencies, no build script.

## Quick start

```sh
cargo build --release
./target/release/b64url encode --url-safe "hello?"
./target/release/b64url decode "aGVsbG8_"
```

Output:

```
aGVsbG8_
hello?
```

## Commands

| Command | Flags | Behaviour |
| --- | --- | --- |
| `encode` | `--url-safe` | Standard padded Base64 by default. URL-safe alphabet without `=` when flagged. |
| `decode` | none | Accepts standard and URL-safe alphabets, padded or unpadded. |
| `--help` | none | Print usage. |

## Flags

| Flag | Applies to | Meaning |
| --- | --- | --- |
| `--url-safe` | `encode` | Use `-` and `_`; omit trailing padding. |
| `--help`, `-h` | all | Print usage and exit 0. |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success or help. |
| `1` | Decode error. |
| `2` | Usage error. |

## Examples

```sh
$ b64url encode "hello?"
aGVsbG8=
$ b64url encode --url-safe "hello?"
aGVsbG8_
$ b64url decode "aGVsbG8_"
hello?
$ b64url decode "a$c="
decode error: invalid character '$'
$ echo $?
1
```

## Notes

- Decode maps `+`/`/` and `-`/`_` to the same values.
- Padding is optional on decode; canonical trailing bits are checked.
- Output is written as raw bytes, so decode adds no newline.

## Tests

```sh
cargo test
cargo check --all-targets
```
