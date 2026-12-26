# Reference documents: NIST

One standard, because `crypto-ec` implements its signature generation: the
ECDSA signature over P-256 and P-384 (D-200) follows its steps, and a step is
checkable only against its source.

Nothing here is compiled, linked, or read at run time. This is a document.
Rule R8 of the safety policy is about dependencies and is untouched:
`Cargo.lock` still lists only workspace members.

## What is here

| File | Document | Retrieved | Bytes | SHA-256 |
|------|----------|-----------|-------|---------|
| `fips186-5.pdf` | FIPS 186-5, *Digital Signature Standard (DSS)*, National Institute of Standards and Technology, 3 February 2023, 86 pages, `doi:10.6028/NIST.FIPS.186-5` | 2026-12-26 from `https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.186-5.pdf` | 1844414 | `fbb9c7c2ba442f03c57b63b43c888311903c9d0f29f89b06efdebd9b619140c5` |

It was fetched twice and the two fetches agreed byte for byte.

## Errata

NIST lists potential corrections at
`https://csrc.nist.gov/pubs/fips/186-5/final`, read 2026-12-26. Two concern
this repository: steps 1.1 and 1.2 of appendix A.3.3 do not state the
length of the two octet strings, and NIST states the intent as
`ceil(len(n) / 8)` octets, the length of RFC 6979. For P-256 that is
thirty-two and for P-384 forty-eight, the lengths `nonce` uses.

## Terms

NIST states at
`https://www.nist.gov/open/copyright-fair-use-and-licensing-statements-srd-data-software-and-technical-series-publications`,
read 2026-12-26, that works of its employees are not subject to copyright
in the United States and grants a worldwide, royalty-free right to reprint
them elsewhere. The file is unmodified. Republished courtesy of the
National Institute of Standards and Technology.

## What is cited from it

- Section 6.3: `0 < k < n`, a new `k` for every signature.
- Section 6.4.1: signature generation. Step 10 destroys `k` and its
  inverse; step 11 outputs failure when `r` or `s` is zero and `k` was
  derived.
- Appendix A.3.3: the derived `k`, the procedure of RFC 6979, section 3.2.
- Appendix B.1: the inverse modulo `n`, where a constant-time algorithm
  with the same result is allowed.

## Where it differs from RFC 6979

RFC 6979, section 3.4 draws a new `k` when `r` is zero, and its erratum
3812 adds `s`. FIPS 186-5 outputs failure. `crypto-ec` follows FIPS 186-5.
Neither case has a known input.

## Who cites it

`crates/crypto/ec/src/ecdsa.rs`, `crates/crypto/ec/src/nonce.rs`, D-200, and
section 11.7 of
[document 11](../11-cryptography-and-tls.md).
