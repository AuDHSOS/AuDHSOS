# crypto-ec

The elliptic curve operations a TLS 1.3 client needs: X25519 and P-384
ECDH for the key exchange, and Ed25519 and ECDSA over P-256 and P-384 for
checking the signatures on certificates and on the handshake. Two keys
sign: Ed25519 for the Secure Shell client, and `ecdsa::PrivateKey` over
P-256 and P-384 for a TLS 1.3 server outside this repository.

The two ECDSA curves share everything but their constants. Both are short
Weierstrass curves whose `a` is minus three, so one set of Jacobian
formulas covers them; neither group order has a shape a Solinas reduction
can use, so one Montgomery multiplication covers all four moduli. What is
written twice is what actually differs: the prime, the order, the curve
constant, and the base point. `montgomery` and `jacobian` hold the
arithmetic, `p256` and `p384` hold the numbers and the ECDSA on top of
them.

P-384 is not decoration. A certificate chain that ends at a P-384 root
cannot be walked to the end without it, and the roots that sign the
public web include such roots — Google Trust Services issues from a P-256
intermediate under `GTS Root R4`, whose key is P-384.

The split that shapes the crate is between secret and public inputs.
X25519 multiplies a secret scalar, so its ladder is constant time: masked
conditional swaps, no branch and no index on the scalar. Signature
verification touches nothing secret — a public key, a message, and a
signature are all on the wire — so it uses ordinary double-and-add, which
is simpler and easier to check.

ECDSA signing is product surface (D-200). `ecdsa::PrivateKey` follows FIPS
186-5, section 6.4.1, with the nonce of RFC 6979, section 3.2. The trait
`ecdsa::Suite` binds a curve to its hash, as TLS 1.3 does:
`p256::PrivateKey` signs with SHA-256, `p384::PrivateKey` with SHA-384, and
`sign` takes the message. The secrets, and what each runs on:

| Secret | Operation |
|--------|-----------|
| key `d`, range check | `in_range`: subtraction of the order, borrow and zero test as `Choice` |
| nonce `k`, derivation | HMAC with the hash of the suite, over inputs of fixed length |
| nonce `k`, range check | `in_range`; only the refusal of a candidate is observable |
| `k * G`, `d * G` | `complete::Point::mul_secret`: a doubling and an addition behind a mask for each of the 256 or 384 bits, leading zeros included |
| projective `X, Y, Z` | `to_affine_secret`: the power `p - 2`, a public exponent |
| inverse of `k` | `SecretElement::invert`: the power `n - 2`, a public exponent |
| `r * d`, `e + r * d`, `s` | `SecretElement::mul`, `add`: masked reductions |

`sign` verifies the signature before returning it and wipes a refused one.
The check is the variable-time verifier, so the time of `sign` depends on
the public key, the digest, and the signature, and on nothing secret.
The feature `test-signing` adds `sign_digest`, for the test certificate that
pairs P-256 with SHA-384; it runs the same code.

Every field element among these values is a `SecretElement`. The type is not
the `Element` of verification and has none of its variable-time operations,
so a secret that reaches one does not compile. `ecdsa::Suite` is sealed, so
no other crate can supply a `verify` that accepts everything.

The claim is about branches and memory indices. It assumes that the
multiplication instruction of the processor takes the same time for every
operand; safe Rust cannot switch a processor into a mode that promises it.
Document 11, section 11.7 holds a measurement where an Apple M3 Max does
not quite. Power, radiation, and faults that
skip the check itself are not covered. The code is generic, so the crate
that uses it compiles it, under its own profile.

P-384 ECDH multiplies a secret scalar (D-199). `p384::ecdh` runs it on
`complete`, the complete formulas of Renes, Costello and Batina
(`docs/iacr/2015-1060.pdf`, section 3.2), over `SecretElement`:
`montgomery_secret` for products, masked reductions for sums and
differences, a double and an add at every bit with the sum behind a
mask. `jacobian` and `Element` stay the arithmetic of verification.

Ed25519 signing is product surface, because a Secure Shell client
authenticates with a key of its own (D-135). Two functions see a secret
and are written for it: `Point::mul_secret` and `Scalar::mul_secret`
double and add at every position and keep the sum behind a mask, where
`Point::mul` and `Scalar::mul` add only where a bit is set and are for the
public scalars a verifier reduces. `subtract_order`, which ends every
scalar addition, takes its difference behind a mask in a fixed two rounds
for the same reason. Nothing enforces the boundary: a caller that hands a
secret to the public multiplication is wrong, and the name is all that
says so.

Constant time keeps a secret out of the timing; it leaves the value in
memory. `sign`, `public_key`, `expand`, and the X25519 ladder overwrite
the scalar, the prefix, the nonce, and the working registers before they
return. `ecdsa::PrivateKey` wipes its scalar on drop, and `sign` wipes `K`,
`V`, `k`, its inverse, `r * d`, `e + r * d`, and the projective point.

Wiping a variable leaves the copies the compiler made of it: spilled
registers, moved values, return slots. `new` and `sign` therefore run in a
function kept out of line and then overwrite the 32 KiB of stack below
their frame. A scan of the dead stack for `d`, `k`, `k^-1`, `r * d`, and
`e + r * d` in three encodings found nothing after `sign`, after a refused
signature, and after a dropped key, for both curves, on `AArch64` without
LTO, with thin and with fat LTO and without optimization, and on x86-64
after `sign` in the three optimized builds. What stays:

- Registers. After `sign`, vector registers can hold values computed from
  the secrets. In P-256 builds these were half of `d` (`AArch64`, thin and
  fat LTO), half or a part of `e + r * d` (`AArch64` without LTO), and on
  x86-64 with fat LTO the whole of `e + r * d` in two registers. `e` and
  `r` follow from the message and the signature, so `e + r * d` gives the
  key. Some P-384 builds left values computed from the secrets that the
  review could not name. Code of the caller overwrites the registers at a
  time nobody controls; safe Rust cannot. The functions of a key exchange
  leave parts of their results in registers in the same way.
- The key itself, where its holder keeps it, and where it was before a
  move. A caller that moves a key leaves its bytes behind, and the
  compiler can add a move of its own when `new` returns into the caller: one
  combination of builds during the review of D-200 did.
- The argument of `new`, which the caller wipes.
- The results of `p384::ecdh` and `x25519`, which the caller holds.
- `ed25519`: `sign`, `public_key`, and `expand` wipe variables, not the
  stack.

`p384::ecdh` and `x25519` wipe the stack in the same way, 24 KiB and 16 KiB.
The caller needs that much free stack below its own frame.

`Scalar`, `Fe`, `SecretElement`, and `complete::Point` are `Copy` and cannot
carry a `Drop`, so they offer `clear` and the caller says when; none
reaches a formatter, because `Debug` prints type names only.

## Where the numbers come from

The P-256 constants are the ones NIST publishes for that curve. The P-384
constants are RFC 5903, section 3.2, which `docs/rfc/rfc5903.txt` holds
verbatim; RFC 5114, section 2.7, states the same values independently and
agrees with it.

The vectors are of the same kind. P-256 is checked against RFC 6979,
appendix A.2.5, and P-384 against appendix A.2.6, nonces included. P-384 is
also checked against RFC 5903, appendix 8.2, whose two key pairs and shared
point are three multiplications the test did not compute. `p384::ecdh`
reaches the same three values over `complete`.
