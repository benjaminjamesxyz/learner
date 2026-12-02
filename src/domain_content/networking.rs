use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/networking/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/networking/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/networking/tutor.md");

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
