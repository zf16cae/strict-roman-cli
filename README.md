# strict-roman-cli

A small Rust exercise for converting Roman numerals with strict subtractive validation. The CLI accepts a numeral or an integer and rejects forms that are not canonical.

## What it checks

- Symbols are limited to I, V, X, L, C, D, M.
- Subtractive pairs are only IV, IX, XL, XC, CD, CM.
- Repeated symbols must still produce the canonical form.
- Values are limited to 1..3999.
- Lowercase input is rejected.

## Usage

```sh
cargo run -- MCMXCIV --to int
# 1994
```

```sh
cargo run -- 2024 --to roman
# MMXXIV
```

## Edge cases

- `IIII` fails because the canonical form is `IV`.
- `IC` fails because `I` cannot subtract from `C`.
- `MMMM` fails because it is outside the supported range.
- A trailing newline or spaces around the argument are ignored.

## Tests

```sh
cargo test
```

## Limits

The converter follows the common 1..3999 range. It does not try to support overlines, zero, negative numbers, or alternative subtractive forms.
