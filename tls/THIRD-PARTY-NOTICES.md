# Third-party notices for the TLS build

The TLS build of ironwork for COBOL is licensed under AGPL-3.0-or-later, as ironwork is (see
[`../LICENSE`](../LICENSE) and [`../THIRD-PARTY-NOTICES.md`](../THIRD-PARTY-NOTICES.md)). It also
compiles in the crates below, each under its own licence, at the versions `Cargo.lock` pins. Each
crate's source, as fetched from crates.io, carries its licence text.

## Compiled into the binary

| Crate | Version | Licence | What it does here |
|---|---|---|---|
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | TLS 1.2 and 1.3 |
| rustls-webpki | 0.103.17 | ISC | Certificate chain and name verification |
| rustls-pki-types | 1.15.1 | MIT OR Apache-2.0 | Certificate and key types, PEM reading |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | Cryptography, through AWS-LC |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | AWS-LC, including code derived from BoringSSL and OpenSSL; ML-KEM for the X25519MLKEM768 key exchange |
| webpki-roots | 1.0.10 | CDLA-Permissive-2.0 | The Mozilla root certificates, used when no `sslrootcert` is given |
| untrusted | 0.9.0 | ISC | Safe parsing of untrusted input |
| subtle | 2.6.1 | BSD-3-Clause | Constant-time comparison |
| zeroize | 1.9.0 | Apache-2.0 OR MIT | Clearing secrets from memory |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Lazy statics |

## Used to build it, not compiled in

| Crate | Version | Licence |
|---|---|---|
| cc | 1.5.1 | MIT OR Apache-2.0 |
| cmake | 0.1.58 | MIT OR Apache-2.0 |
| find-msvc-tools | 0.1.14 | MIT OR Apache-2.0 |
| jobserver | 0.1.36 | MIT OR Apache-2.0 |
| getrandom | 0.4.3 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| libc | 0.2.189 | MIT OR Apache-2.0 |
| r-efi | 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 |

The tests also use rcgen and its dependencies to make throwaway certificates; none of them reach
the binary.
