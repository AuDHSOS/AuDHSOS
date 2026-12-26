# Reference documents: IACR

One paper, because `crypto-ec` implements two of its algorithms. The
complete formulas of the P-384 key exchange (D-199) and of the ECDSA
signatures (D-200) are transcribed line by line from it, and a
transcription is checkable only against its source.

Nothing here is compiled, linked, or read at run time. This is a document.
Rule R8 of the safety policy is about dependencies and is untouched:
`Cargo.lock` still lists only workspace members.

## What is here

| File | Document | Retrieved | Bytes | SHA-256 |
|------|----------|-----------|-------|---------|
| `2015-1060.pdf` | Joost Renes, Craig Costello and Lejla Batina, *Complete addition formulas for prime order elliptic curves*, IACR Cryptology ePrint Archive, report 2015/1060, 25 pages, built 2016-03-08 | 2026-12-01 from `https://eprint.iacr.org/2015/1060.pdf`, by hand | 381406 | `b836c9cf41f7826f2c5a6e252487b5013a4da6dc9838da11397c4022a1567326` |

## Which version this is

The ePrint version, the authors' full version of the paper published at
EUROCRYPT 2016, LNCS 9665, pages 403 to 428. The published version is
behind Springer's paywall. On 2026-12-01 ePrint answered an automated
request with a Cloudflare challenge (`403`, `cf-mitigated: challenge`),
the gate `docs/uefi/README.md` records for the UEFI Forum, so the file was
downloaded in a browser and the checksum stands in for the fetch.

## Terms

Copyright is the authors'. ePrint serves the paper to anyone at no charge
and grants no licence for redistribution: the second case of D-124. The
file is unmodified, stays inside this repository, is not redistributed
under this repository's licence, and goes if an author objects, with the
citations that point at it.

## What is cited from it

- Section 3.2, Algorithm 4: complete projective addition for `a = -3`,
  `12M + 2m_b + 29a`.
- Section 3.2, Algorithm 6: exception-free doubling for `a = -3`,
  `8M + 3S + 2m_b + 21a`.

Both are complete on a prime order curve: one sequence of field
operations for every pair of points, the neutral element and `P + P`
included.

## Who cites it

`crates/crypto/ec/src/complete.rs`, D-199, D-200, and section 11.2 of
[document 11](../11-cryptography-and-tls.md).
