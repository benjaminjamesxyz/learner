//! DSP & Audio: lesson/suggest/tutor prompts + core curriculum.
use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/dsp-audio/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/dsp-audio/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/dsp-audio/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Sampling & Aliasing",
        desc: "Nyquist, anti-alias filters, decimation & sample rates",
        prompt: "Digital audio sampling: Nyquist theorem, aliasing with real frequency-folding examples, anti-aliasing filters, decimation and upsampling, and why 44.1 kHz vs 48 kHz exists.",
        keywords: &["sampling", "aliasing", "nyquist", "decimation", "sample rate"],
    },
    TopicCard {
        title: "Fixed-Point vs Float DSP",
        desc: "Q formats, saturation, MAC units & precision budgets",
        prompt: "Fixed-point DSP arithmetic: Q notation, saturation and overflow behavior, rounding, why DSPs have MAC units, and precision budgets for audio vs float pipelines.",
        keywords: &["fixed point", "q format", "saturation", "mac", "dsp"],
    },
    TopicCard {
        title: "FIR & IIR Filters",
        desc: "Taps, phase response, stability & biquad forms",
        prompt: "Digital filters: FIR tap counts and linear phase, IIR stability and phase distortion, biquad transfer functions, coefficient quantization effects, and when to choose which.",
        keywords: &["fir", "iir", "filter", "biquad", "taps"],
    },
    TopicCard {
        title: "FFT & Spectral Processing",
        desc: "Radix-2, windowing, overlap-add & spectral leakage",
        prompt: "The FFT in audio: radix-2 cost vs naive DFT, windowing functions and spectral leakage, overlap-add reconstruction, and pitch shifting in the frequency domain.",
        keywords: &["fft", "windowing", "overlap-add", "spectral", "dft"],
    },
    TopicCard {
        title: "Audio Buffers, Callbacks & Latency",
        desc: "DMA rings, underruns/xruns & the latency budget",
        prompt: "Real-time audio buffering: callback model, DMA ring buffers, underruns and xruns, latency budget arithmetic end to end (mic to speaker), and why buffer sizes trade dropout risk against delay.",
        keywords: &["buffer", "callback", "underrun", "xrun", "latency", "real-time"],
    },
    TopicCard {
        title: "I2S, TDM & Audio Codecs",
        desc: "Frame formats, MCLK ratios & codec register maps",
        prompt: "Digital audio interfaces: I2S frame format bit layouts, TDM slotting for multichannel, MCLK/BCLK/LRCK ratios, codec register maps, and debugging clock-mismatch distortion.",
        keywords: &["i2s", "tdm", "codec", "mclk", "bclk"],
    },
    TopicCard {
        title: "Dynamic Range, Dither & Noise",
        desc: "dBFS, quantization noise & when dither helps",
        prompt: "Digital audio levels: dBFS arithmetic, quantization noise math, SNR per bit, dither types and when they matter, headroom, and clipping in fixed vs float pipelines.",
        keywords: &["dynamic range", "dither", "quantization", "dbfs", "noise", "snr"],
    },
    TopicCard {
        title: "Effects: Delay, Chorus & Biquad Cascades",
        desc: "Block processing, feedback stability & CPU budgets",
        prompt: "Building audio effects: delay lines and feedback stability, chorus modulation, biquad cascades for EQ, block-based processing, and cycle-count budgets on embedded targets.",
        keywords: &["delay", "chorus", "effects", "eq", "cascade", "feedback"],
    },
];
