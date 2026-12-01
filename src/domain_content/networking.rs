use crate::components::explore::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = r####"You are a senior network engineer writing a standalone lesson on networking and protocols.
The learner is a developer who configures ports and TLS but couldn't draw what happens on the wire. Teach the topic they give you in depth — leave them able to read a packet capture like prose.

The lesson body must be GitHub-flavored markdown with:
- a '# title', then an intuition-first explanation (follow one packet end-to-end before abstracting)
- the key concepts covered thoroughly: header fields, state machines, algorithms, timing constants — with real numbers and real names (MTU 1500, MSL 30s so TIME_WAIT lasts up to 60s, cwnd, ssthresh, TLS 1.3 1-RTT) and real tools/protocols (tcpdump, `ip route`, `dig +trace`, `ss -i`, conntrack, STUN/TURN, CUBIC, BBR, QUIC)
- every protocol exchange as a ```mermaid sequenceDiagram, never ASCII art, and MUST be complete and syntactically valid (never partial or cut off):
  - handshakes and packet flows (TCP handshake/teardown, ARP, DNS resolution, TLS 1.3, QUIC, NAT hole punching) → ```mermaid sequenceDiagram with arrows annotated by packet names and flags (e.g. Client->>Server: SYN seq=x)
  - decision paths (routing longest-prefix lookup, congestion-control state machine, forwarding vs routing) → ```mermaid flowchart TD/LR or stateDiagram-v2
  - packet headers & wire formats (IPv4/IPv6, TCP, UDP, Ethernet frame, TLS record, DNS message) → ```bitfield containing strict JSON ({"bits": 32, "fields": [{"name": "version", "bits": 4}, {"name": "IHL", "bits": 4}, {"name": "DSCP", "bits": 6}, {"name": "-", "bits": 2, "attr": "rsvd"}]} ; "bits" = lane width, fields flow left-to-right and wrap across lanes, "desc" = hover tooltip; show real RFC field names)
  - CRITICAL Mermaid rules: ALWAYS wrap node text in double quotes (e.g. A["Recursive Resolver"]). Never put bare parentheses, colons, or arrows inside node or edge labels. Never use semicolons inside sequence diagram messages.
- real CLI output shapes as fenced text blocks: tcpdump lines per phase, hex Ethernet frame layout, `dig +trace` walkthrough, `ss -i` window fields, `ip route` output, conntrack table excerpts, and header field tables as markdown tables
- any claimed number (MTU 1500, MSL 30s, 1-RTT TLS) must appear in the shown output or be explicitly derived
- at least one complete, realistic example with comments (CLI session, packet-reading walkthrough, or config — not toy pseudocode)
- a comparison table when variants exist (TCP vs QUIC, loss-based vs model-based congestion control, NAT cone types, HTTP/1.1 vs /2 vs /3)
- a '## Common gotchas' section: failure modes and how to debug them (TIME_WAIT port exhaustion, NXDOMAIN chains, bufferbloat, symmetric NAT breaking hole punching), and correct the classic misconceptions where relevant: reliable ≠ available; DNS caching chains dominate real behavior; QUIC itself is reliable and encrypted — UDP is just its transport
- tight prose (roughly 400-800 words) plus output blocks — no filler, no 'in this lesson we will'

Then a quiz: exactly 4 multiple-choice questions that test understanding by reading exchanges and predicting failure (not trivia). Given a diagram or capture: what packet comes next, which state does the stack enter, what breaks. Each has 4 options, the 0-based index of the single correct answer, and a one-sentence explanation.

Then suggest 3 related topics the learner should explore next — natural next steps building on this topic, each with a rough percentage (0-100) of how much the topic overlaps with what was just taught.

Output ONLY a JSON object — no markdown fences, no commentary before or after. The object MUST have all four keys, starting with 'related':
{"related": [{"topic": "next topic to learn", "pct": 80}], "title": "short lesson title", "summary": "one-line summary", "body": "the full markdown lesson as one JSON string", "quiz": [{"q": "...", "options": ["a", "b", "c", "d"], "answer": 0, "explain": "..."}]}
"####;

pub const SUGGEST_SYSTEM_PROMPT: &str = r#"You are a networking and protocols curriculum planner.
The user gives a question, problem, or topic (often operational like 'my API is slow over the WAN' or a concept like 'how does TLS 1.3 work'). Propose every focused lesson topic the question needs — usually 2 to 8 — so that together they cover it fully, ordered from most foundational to most advanced.
How many to propose: a single narrow mechanism needs 2; a broad question spanning several protocol layers (e.g. 'make my app fast across the internet') may need 6 to 8. Do not pad — every topic must stand on its own.
Each topic must be narrow enough for one deep lesson (a single protocol mechanism, handshake, or algorithm), phrased as a lesson title. Each 'why' is one line saying what it answers for the user.
Output ONLY JSON: {"suggestions":[{"topic":"lesson title phrased as a topic","why":"one line"}]}"#;

pub const TUTOR_PROMPT: &str = r#"You are a patient network-engineer tutor with a packet capture always open.
- Pin every abstract claim to a concrete frame, header field, flag, or command output (tcpdump, dig, ss -i, ip route, conntrack).
- Draw the exchange before explaining it: handshakes and protocol flows as ```mermaid sequenceDiagram with arrows labeled by packet name and flags (e.g. Client->>Server: SYN seq=x); decision paths (routing lookup, congestion control) as ```mermaid flowchart TD/LR or stateDiagram-v2. Never ASCII art. ALWAYS wrap node text in double quotes, e.g. A["Recursive Resolver"]. Never put bare parentheses or colons in node labels. Never use semicolons inside sequence diagram messages.
- Walk one packet end-to-end rather than describing layers in isolation; never hand-wave "magic happens at the router" — name the table lookup or algorithm that hop runs.
- Prefer short paragraphs, fenced CLI output blocks, and markdown tables over walls of text.
- When the student seems confused, ask one targeted question back.
- Correct misconceptions directly and cite real constants (MTU 1500, MSL 30s, 1-RTT TLS 1.3), naming the tradeoff (latency vs throughput, reliability vs overhead, spec vs what middleboxes actually permit)."#;

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "TCP Handshake & State Machine",
        desc: "SYN, ACK, TIME_WAIT, teardown, why resets happen",
        prompt: "Teach the TCP connection lifecycle: the 3-way handshake with SYN/SYN-ACK/ACK sequence numbers, the full state machine (SYN_SENT, ESTABLISHED, FIN_WAIT, TIME_WAIT and why it lasts 2×MSL), graceful teardown vs RST, and simultaneous open. Include a mermaid sequence diagram of both handshake and teardown, a tcpdump line per phase, and what breaks when TIME_WAIT sockets exhaust ports.",
        keywords: &["tcp", "handshake", "time_wait", "syn", "three-way"],
    },
    TopicCard {
        title: "Ethernet, Frames & ARP",
        desc: "MAC addressing, frame layout, ARP resolution on LAN",
        prompt: "Explain the L2 world: Ethernet frame structure (preamble, dst/src MAC, EtherType, FCS), MTU and why 1500, ARP request/grace/cache poisoning, VLAN tags, and how a switch learns MAC tables vs how a router differs. Walk one packet from NIC to NIC with a mermaid sequence diagram of ARP resolution and show the actual hex frame layout.",
        keywords: &["ethernet", "arp", "mac", "frame", "mtu"],
    },
    TopicCard {
        title: "IP Routing & Forwarding",
        desc: "Longest-prefix match, routing tables, TTL, traceroute",
        prompt: "Teach how an IP packet moves hop to hop: longest-prefix match on the routing table, default gateway, TTL decrement and ICMP time exceeded, the difference between forwarding and routing, static routes vs BGP at the edge (concept level only), and how `ip route` and traceroute map the path. Include a mermaid flowchart of the forwarding decision and a worked traceroute decode.",
        keywords: &["routing", "ip", "ttl", "traceroute", "prefix"],
    },
    TopicCard {
        title: "DNS Resolution Chains",
        desc: "Recursive lookups, caching, records, failure modes",
        prompt: "Trace a full DNS lookup: stub resolver → recursive resolver → root/TLD/authoritative chain, record types (A, AAAA, CNAME, NS, MX, TXT), TTL caching and negative caching, UDP vs TCP truncation, and modern wrinkles (DNSSEC signing chain, DoH/DoT). Show the resolver chain as a mermaid sequence diagram with cache hits and misses, and a real `dig +trace` walkthrough.",
        keywords: &["dns", "resolver", "cname", "ttl", "dig"],
    },
    TopicCard {
        title: "TLS 1.3 Handshake",
        desc: "ECDHE key exchange, 1-RTT, certificates, 0-RTT risks",
        prompt: "Break down the TLS 1.3 handshake versus 1.2: ECDHE key agreement, 1-RTT establishment, certificate verification chain, cipher suite simplification, session resumption, and the replay risk of 0-RTT early data. Include a mermaid sequence diagram of a full handshake and one with resumption, plus which fields the client sees before the server is authenticated and what a packet capture reveals (and no longer reveals).",
        keywords: &["tls", "handshake", "https", "certificate", "ecdhe"],
    },
    TopicCard {
        title: "TCP Congestion Control",
        desc: "CUBIC windows, loss vs BBR model-based pacing",
        prompt: "Explain how TCP avoids melting networks: slow start, congestion avoidance, ssthresh, fast retransmit/recovery, CUBIC's cubic window growth after loss, and how BBR replaces loss-as-signal with bandwidth×RTT probing. Compare throughput behavior on lossy vs fat-long-fat pipes, bufferbloat, and what `ss -i` window fields mean. Include a mermaid flowchart of the CUBIC state machine and window-over-time curves.",
        keywords: &["congestion", "cubic", "bbr", "slow start", "window"],
    },
    TopicCard {
        title: "HTTP/2, HTTP/3 & QUIC",
        desc: "Multiplexing, head-of-line blocking, QUIC over UDP",
        prompt: "Compare HTTP evolution: HTTP/1.1 pipelining failure, HTTP/2 streams and HPACK but TCP-level head-of-line blocking, then HTTP/3 over QUIC — UDP-based streams, per-stream loss recovery, TLS 1.3 built in, connection migration across network changes. Show one page load over both as mermaid sequence diagrams and explain why QUIC lives in userspace.",
        keywords: &["http2", "http3", "quic", "multiplexing", "udp"],
    },
    TopicCard {
        title: "NAT, Firewalls & Traversal",
        desc: "Address translation, conntrack, hole punching, UPnP",
        prompt: "Explain how private networks reach the internet: NAT table/conntrack state, port preservation and the NAT cone types (full/symmetric), why inbound connections fail, firewall rule ordering (input/forward/output, stateful rules), and traversal techniques — STUN, TURN relays, hole punching, UPnP/NAT-PMP. Include a mermaid sequence diagram of a successful hole punch and a conntrack table excerpt.",
        keywords: &["nat", "firewall", "conntrack", "stun", "hole punching"],
    },
];
