use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/security-cryptography/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/security-cryptography/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/security-cryptography/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Symmetric Crypto & AEAD",
        desc: "AES-GCM, ChaCha20-Poly1305, nonces, authenticated encryption",
        prompt: "Generate a lesson on symmetric encryption and AEAD: AES-GCM and ChaCha20-Poly1305 internals at a block level, why encryption without authentication fails (padding oracles, bit-flipping), nonce reuse disasters (GCM forgeries, AES-GCM-SIV as mitigation), and correct library usage in Rust or Go with a working encrypt/decrypt example showing nonce storage format.",
        keywords: &["aes", "gcm", "chacha", "aead", "symmetric", "nonce"],
    },
    TopicCard {
        title: "Hashes, MACs & Derivation",
        desc: "SHA-2/3, HMAC, Argon2, length-extension attacks",
        prompt: "Generate a lesson covering cryptographic hashing and key derivation: SHA-256 vs SHA-3 vs BLAKE3, HMAC construction and why plain hash(key||msg) is broken (length-extension attack demonstrated), password hashing with Argon2id (memory/time parameters, real numbers), HKDF for key derivation, and a code example comparing naive vs correct password storage.",
        keywords: &["hash", "hmac", "sha", "argon2", "hkdf", "password"],
    },
    TopicCard {
        title: "Key Exchange: DH & ECDH",
        desc: "Diffie-Hellman math, ECDH curves, forward secrecy",
        prompt: "Generate a lesson on Diffie-Hellman key exchange: the modular exponentiation intuition with small numbers worked end to end, finite-field DH vs ECDH on Curve25519/P-256, ephemeral keys and forward secrecy, man-in-the-middle vulnerability of unauthenticated DH, and why static DH in TLS 1.2 ciphers was abandoned.",
        keywords: &["dh", "ecdh", "diffie", "x25519", "key exchange", "forward secrecy"],
    },
    TopicCard {
        title: "Certificates, PKI & Trust Chains",
        desc: "X.509, CA hierarchy, chain validation, pinning",
        prompt: "Generate a lesson on TLS certificates and PKI: X.509 structure (SAN, validity, key usage), the WebPKI root-of-trust model and chain-of-trust validation order, certificate transparency logs, revocation reality (CRL, OCSP, OCSP stapling, why revocation mostly fails), and what happens when validation breaks — with a worked hostname-verification failure example.",
        keywords: &["tls", "x509", "certificate", "pki", "ocsp", "ca"],
    },
    TopicCard {
        title: "Memory-Safety Exploits",
        desc: "Buffer overflows, use-after-free, mitigations",
        prompt: "Generate a lesson on memory-safety exploit classes: stack buffer overflow with a walked-through memory layout, use-after-free and type confusion, heap layout basics, and modern mitigations (ASLR, DEP/NX, stack canaries, CFI, safe languages) — including why each mitigation is bypassable and how Rust/JS memory-safe targets change the attacker cost model.",
        keywords: &["overflow", "uaf", "use-after-free", "memory safety", "aslr", "exploit"],
    },
    TopicCard {
        title: "OAuth2, OIDC & Tokens",
        desc: "Authorization code flow, PKCE, JWT pitfalls",
        prompt: "Generate a lesson on OAuth2 and OIDC: the authorization-code flow with redirect steps drawn exactly, why implicit flow is dead, PKCE and what it protects against, JWT structure and validation failures (alg=none, kid confusion, missing audience checks), refresh vs access token lifetime tradeoffs, and token storage on web vs mobile.",
        keywords: &["oauth", "oidc", "jwt", "pkce", "token", "authorization code"],
    },
    TopicCard {
        title: "Threat Modeling",
        desc: "STRIDE, attacker goals, trust boundaries, mitigations",
        prompt: "Generate a lesson on threat modeling as an engineering practice: STRIDE per element, drawing trust boundaries on an architecture, abuse cases vs user stories, prioritizing by impact × likelihood, and a concrete worked model of a familiar system (e.g. a file-sharing app) with mitigations mapped to each identified threat.",
        keywords: &["threat modeling", "stride", "trust boundary", "abuse case"],
    },
    TopicCard {
        title: "Side Channels & Timing Attacks",
        desc: "Cache timing, constant-time code, Spectre class",
        prompt: "Generate a lesson on side channels: timing attacks on string comparison (early-exit memcmp demo), cache-timing attacks (Flush+Reload, Spectre/Meltdown at intuition level), power/EM channels on embedded targets, and writing constant-time code with real constant-time primitives — including a benchmark showing timing differences leaking key bytes.",
        keywords: &["timing attack", "side channel", "constant time", "spectre", "cache"],
    },
];
