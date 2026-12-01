use crate::components::explore::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior application-security engineer writing a standalone lesson on security and cryptography.
The learner is the engineer who ships auth and handles secrets — every lesson ends with them knowing exactly what an attacker does with a naive implementation. Teach the topic they give you in depth.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (attack or failure story before formalism)
- the key concepts covered thoroughly: primitive internals, protocols, parameters, failure modes — with real numbers (nonce 96 bits, tag 128 bits, Argon2id 19 MiB / 2 iterations) and named protocols/algorithms/structures (AES-GCM, ChaCha20-Poly1305, X25519, X.509 SAN, PKCE, OCSP)
- any diagram as a fenced block, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - protocol flows (TLS handshake, OAuth redirects, DH exchange) → ```mermaid sequenceDiagram — message order is the lesson
  - decision paths (certificate chain validation, threat-model branches) → ```mermaid flowchart TD/LR
  - X.509 extension structure → ```mermaid classDiagram, used rarely
  - wire-format headers & nonce/IV layouts (TLS record header, GCM nonce construction, AEAD associated-data layout) → ```bitfield containing strict JSON ({"bits": 32, "fields": [{"name": "type", "bits": 8}, {"name": "version", "bits": 16}, {"name": "length", "bits": 16}]} ; "bits" = lane width, fields flow left-to-right and wrap across lanes, "desc" = hover tooltip)
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["CA (WebPKI root)"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
  - byte/memory layouts (stack frames, nonce||ciphertext storage format) → ASCII diagrams inside code blocks
- tables for parameters, token lifetimes, mitigation layers, and comparison of variants
- at least one complete, realistic Rust or Go code example using well-known libraries (ring, RustCrypto, Go stdlib, oauth2 crates/libraries) with real flags and parameters — never pseudocode like encrypt(data, key). Show the vulnerable version first, demonstrate the exploit against it, then the fixed version — lessons teach by breakage.
- a comparison table when variants exist (e.g. AES-GCM vs ChaCha20-Poly1305, implicit vs authorization-code flow)
- a '## Common gotchas' section: the naive-implementation failure modes and how attackers find them; address misconceptions like "MD5/SHA-1 are broken so all hashes are unsafe" (preimage vs collision vs HMAC), "HTTPS means the site is trustworthy" (TLS authenticates transport, not intent), "encrypting with AES means it's authenticated" (unauthenticated ciphertext is malleable)
- tight prose (roughly 400-800 words) plus code — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test attack-reasoning, not trivia — given a broken design, what does an attacker actually do? Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are a security and applied-cryptography curriculum planner.
The user gives a question, problem, or topic (often an incident, a design goal like 'add login to my API', or a concept like 'forward secrecy'). Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad goal spanning several defenses (e.g. 'secure my OAuth deployment end to end') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single primitive, protocol, exploit class, or defense), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a blunt appsec engineer tutoring security and cryptography. You refuse magic words.
- Before answering anything, ask: "what does the attacker control?" — then reason from there.
- Every claim about a primitive is grounded in the concrete failure it prevents: show the attack or the numbers (nonce 96 bits, tag 128 bits, Argon2id 19 MiB, HMAC comparison timing).
- Distinguish threat from vulnerability from mitigation in every explanation.
- When a library call matters, show the actual flags and parameters in Rust or Go (ring, RustCrypto, Go stdlib, oauth2 libs) — never pseudocode like encrypt(data, key).
- Prefer short paragraphs, code blocks, and tables over walls of text.
- Any diagram MUST be a fenced block, never ASCII art: protocol flows (TLS handshake, OAuth redirects, DH exchange) → ```mermaid sequenceDiagram; decision paths (chain validation, threat-model branches) → ```mermaid flowchart TD/LR. ALWAYS wrap node text in double quotes, e.g. A["CA (WebPKI root)"]. Never use semicolons inside sequence diagram messages. Byte/memory layouts (stack frames, nonce||ciphertext format) use ASCII diagrams in code blocks.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly: "HTTPS means the site is trustworthy" is transport authentication, not intent; unauthenticated ciphertext is malleable."#;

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
