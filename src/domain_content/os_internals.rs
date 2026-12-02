use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/os-internals/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str =
    include_str!("../../prompts/domains/os-internals/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/os-internals/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Syscalls & Process Lifecycle",
        desc: "fork, exec, wait, exit, syscall dispatch",
        prompt: "Generate a lesson tracing a process from fork() through execve() to exit: how a syscall traps into the kernel (syscall instruction, entry trampoline, syscall table), what fork actually copies (page tables, COW), what exec replaces, and how wait/reaping works with zombies. Include strace output of a real program as the running example.",
        keywords: &["syscall", "fork", "execve", "process", "zombie"],
    },
    TopicCard {
        title: "Threads & the Scheduler",
        desc: "CFS, EEVDF, runqueues, context switches, vruntime",
        prompt: "Generate a lesson on how Linux schedules threads: task_struct, runqueues, the CFS→EEVDF evolution, virtual runtime and time slices, preemption and context-switch cost, and nice values / cgroup CPU weight. Show a perf sched or /proc/schedstat example and explain what the numbers mean.",
        keywords: &["scheduler", "cfs", "eevdf", "context switch", "nice"],
    },
    TopicCard {
        title: "Virtual Memory & Page Tables",
        desc: "4-level page tables, TLB, COW, demand paging",
        prompt: "Generate a lesson on Linux virtual memory: x86-64 4/5-level page tables, TLB and hugepages, demand paging and minor/major faults, copy-on-write in practice, and mmap anonymous vs file-backed. Walk one address translation bit-by-bit and show /proc/<pid>/smaps and a page-fault counter example.",
        keywords: &["page table", "virtual memory", "tlb", "mmap", "page fault"],
    },
    TopicCard {
        title: "Page Cache & Writeback",
        desc: "page cache, dirty pages, flusher threads, fsync",
        prompt: "Generate a lesson on the page cache: how reads and writes hit cached pages, dirty page accounting and writeback (dirty_ratio, flusher threads), what fsync/O_DIRECT actually guarantee, and why free memory \"disappears\". Include a before/after cachestat or /proc/meminfo demonstration of a repeated file read.",
        keywords: &["page cache", "writeback", "fsync", "dirty", "buffer"],
    },
    TopicCard {
        title: "File Systems & Journaling",
        desc: "ext4 layout, journal modes, crash consistency",
        prompt: "Generate a lesson on filesystem internals using ext4: inode/extent layout, directory indexing, the journal (data=ordered vs writeback vs journal), how a crash replays the journal, and fsck/dumpe2fs output as evidence. Compare briefly with XFS/btrfs to show design tradeoffs.",
        keywords: &["ext4", "journal", "inode", "filesystem", "crash"],
    },
    TopicCard {
        title: "Namespaces & cgroups",
        desc: "7 namespaces, cgroup v2 controllers, containers",
        prompt: "Generate a lesson on OS-level isolation: the seven namespace types, what each one virtualizes, cgroup v2 controllers (cpu, memory, io, pids), and how docker/podman assemble containers from these primitives. Demonstrate with unshare, lsns, and reading /sys/fs/cgroup by hand — no container tooling required.",
        keywords: &["namespace", "cgroup", "container", "unshare", "isolation"],
    },
    TopicCard {
        title: "eBPF & Observability",
        desc: "eBPF programs, verifier, maps, tracing tools",
        prompt: "Generate a lesson on eBPF: how a program is loaded and verified, maps, kprobes/tracepoints, and the classic BCC/bpftrace one-liners for observing syscalls, latency, and file I/O live. Show one short bpftrace script end-to-end and what kernel structures it peeks at.",
        keywords: &["ebpf", "bpftrace", "observability", "tracing", "kprobe"],
    },
    TopicCard {
        title: "Signals, OOM & Overcommit",
        desc: "signal delivery, oom_score, overcommit heuristic",
        prompt: "Generate a lesson on signals and memory failure: signal delivery and handlers (SIGSEGV, SIGKILL's uncatchability), how Linux overcommit heuristics work, what triggers the OOM killer, oom_score/oom_score_adj, and how to read an OOM kill in dmesg. Include the vm.overcommit_memory modes and a real OOM log walkthrough.",
        keywords: &["signal", "oom", "overcommit", "sigsegv", "memory"],
    },
];
