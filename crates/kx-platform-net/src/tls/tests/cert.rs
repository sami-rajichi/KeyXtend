//! A server certificate for the loopback's address, made and signed by its own new key at each run, so no key sits in
//! the repository.

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use std::net::Ipv4Addr;

/// DER's tags, by what each holds (X.690 and RFC 5280).
const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const INTEGER: u8 = 0x02;
const BITS: u8 = 0x03;
const BYTES: u8 = 0x04;
const OID: u8 = 0x06;
const TEXT: u8 = 0x0c;
const TIME: u8 = 0x18;
/// A certificate's version and its extensions, and an address among its names.
const VERSION: u8 = 0xa0;
const EXTENSIONS: u8 = 0xa3;
const ADDRESS: u8 = 0x87;

/// Object names: ecPublicKey, prime256v1, ecdsa-with-SHA256, commonName and subjectAltName.
const EC_KEY: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01];
const P256: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07];
const ECDSA: &[u8] = &[0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02];
const COMMON_NAME: &[u8] = &[0x55, 0x04, 0x03];
const ALT_NAMES: &[u8] = &[0x55, 0x1d, 0x11];

/// A certificate and its key.
pub struct Cert {
    der: Vec<u8>,
    key: Vec<u8>,
}

impl Cert {
    /// A new key and the certificate it signs for itself.
    pub fn new() -> Self {
        let (kind, random) = (&ECDSA_P256_SHA256_ASN1_SIGNING, SystemRandom::new());
        let key = EcdsaKeyPair::generate_pkcs8(kind, &random).unwrap();
        let pair = EcdsaKeyPair::from_pkcs8(kind, key.as_ref()).unwrap();
        let body = body(pair.public_key().as_ref());
        let sign = pair.sign(&random, &body).unwrap();
        let parts = [body, seq(&[&der(OID, ECDSA)]), bits(sign.as_ref())];
        Self {
            der: der(SEQUENCE, &parts.concat()),
            key: key.as_ref().to_vec(),
        }
    }

    /// The certificate.
    pub fn der(&self) -> CertificateDer<'static> {
        CertificateDer::from(self.der.clone())
    }

    /// Its key.
    pub fn key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.key.clone()).into()
    }
}

/// The part that is signed: the loopback's address in a certificate from 2020 to 2120, for `public`.
fn body(public: &[u8]) -> Vec<u8> {
    let name = seq(&[&der(OID, COMMON_NAME), &der(TEXT, b"kx-test")]);
    let name = seq(&[&der(SET, &name)]);
    let times = [der(TIME, b"20200101000000Z"), der(TIME, b"21200101000000Z")];
    let key = seq(&[&der(OID, EC_KEY), &der(OID, P256)]);
    let address = der(ADDRESS, &Ipv4Addr::LOCALHOST.octets());
    let alt = seq(&[&der(OID, ALT_NAMES), &der(BYTES, &seq(&[&address]))]);
    seq(&[
        &der(VERSION, &der(INTEGER, &[2])),
        &der(INTEGER, &[1]),
        &seq(&[&der(OID, ECDSA)]),
        &name,
        &seq(&[&times[0], &times[1]]),
        &name,
        &seq(&[&key, &bits(public)]),
        &der(EXTENSIONS, &seq(&[&alt])),
    ])
}

/// `parts` one after the other in a sequence.
fn seq(parts: &[&[u8]]) -> Vec<u8> {
    der(SEQUENCE, &parts.concat())
}

/// `bytes` as a whole number of bits.
fn bits(bytes: &[u8]) -> Vec<u8> {
    der(BITS, &[&[0], bytes].concat())
}

/// One DER value: its tag, its length and its bytes.
fn der(tag: u8, bytes: &[u8]) -> Vec<u8> {
    let len = bytes.len().to_be_bytes();
    let len = &len[len.iter().position(|b| *b != 0).unwrap_or(len.len() - 1)..];
    let mut out = vec![tag];
    if bytes.len() >= 0x80 {
        out.push(0x80 | u8::try_from(len.len()).unwrap());
    }
    out.extend_from_slice(len);
    out.extend_from_slice(bytes);
    out
}
