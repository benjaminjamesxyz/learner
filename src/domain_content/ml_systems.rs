//! ML & AI Systems domain content: prompts and core curriculum topics.

use crate::domains::TopicCard;

pub const LESSON_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/ml-systems/lesson.md");

pub const SUGGEST_SYSTEM_PROMPT: &str = include_str!("../../prompts/domains/ml-systems/suggest.md");

pub const TUTOR_PROMPT: &str = include_str!("../../prompts/domains/ml-systems/tutor.md");

pub const TOPICS: &[TopicCard] = &[
    TopicCard {
        title: "Embeddings & Tokenization",
        desc: "BPE tokens, vector space, cosine similarity, why meaning lives in geometry",
        prompt: "Teach how text becomes numbers: byte-pair encoding with a worked merge example, token embeddings vs positional embeddings, cosine similarity with actual 3-dim vectors. Include a Python snippet counting tokens for a sample sentence and why token boundaries cause spelling/math failures.",
        keywords: &["token", "embedding", "bpe", "tokenizer", "cosine"],
    },
    TopicCard {
        title: "Attention & Transformers",
        desc: "QKV matrices, multi-head split, softmax scores, context window cost",
        prompt: "Explain scaled dot-product attention with a 4-token, 2-head worked example showing real score matrices, then how stacked self-attention + MLP blocks form a transformer. Cover causal masking, KV cache size math (layers × heads × head_dim × seq_len), and why attention is O(n²).",
        keywords: &["attention", "transformer", "self-attention", "kv cache", "qkv"],
    },
    TopicCard {
        title: "Tensors, Shapes & Compute",
        desc: "Shape algebra, broadcasting, FLOPs, memory footprint of a layer",
        prompt: "Teach tensor shape discipline: matmul shape rules, broadcasting pitfalls, and computing FLOPs + parameter memory for a real layer (e.g. 4096×4096 linear: 16.8M params, 33.5 GFLOPs per token). Include a PyTorch snippet verifying shapes and a table of precision formats (fp32/bf16/fp8 bytes per element).",
        keywords: &["tensor", "shape", "flops", "matmul", "memory"],
    },
    TopicCard {
        title: "Training Loop & Backprop",
        desc: "Forward pass, loss, chain rule, autograd, gradient descent step",
        prompt: "Walk one full training step on a tiny 2-layer network with actual numbers: forward pass, MSE loss, backprop gradients by hand, then the same step in PyTorch autograd to verify. Cover computational graphs, why activations must be cached, vanishing gradients, and mixed-precision training.",
        keywords: &["backprop", "gradient", "training", "autograd", "loss"],
    },
    TopicCard {
        title: "Optimizers & Regularization",
        desc: "SGD vs Adam moments, learning-rate schedules, dropout, weight decay",
        prompt: "Compare SGD, momentum, and AdamW with worked update equations on one parameter over 3 steps. Cover warmup + cosine decay schedules, the AdamW weight-decay fix, dropout at train vs inference time, and why loss curves plateau (LR too high vs too low, with recognizable curve shapes).",
        keywords: &["optimizer", "adam", "learning rate", "dropout", "overfitting"],
    },
    TopicCard {
        title: "Inference Serving & Batching",
        desc: "KV cache, continuous batching, prefill vs decode, TTFT vs throughput",
        prompt: "Teach LLM serving mechanics: prefill vs decode phases, KV cache memory math, continuous batching vs static batching, and PagedAttention-style memory management. Include latency/throughput tradeoff numbers (TTFT vs tokens/sec vs batch size) and a diagram of one batched decode step.",
        keywords: &["inference", "batching", "serving", "kv cache", "latency"],
    },
    TopicCard {
        title: "Quantization & Distillation",
        desc: "INT8/INT4 scales, GPTQ/AWQ, LoRA, teacher-student compression",
        prompt: "Explain weight-only quantization with a worked example: one fp32 weight row scaled to INT4, per-group scales, and the resulting perplexity/size tradeoffs. Cover calibration data, LoRA fine-tuning math (rank decomposition, trainable-param fraction), and knowledge distillation with soft targets.",
        keywords: &["quantization", "int8", "int4", "lora", "distillation"],
    },
    TopicCard {
        title: "RAG, Vector Search & Eval",
        desc: "Chunking, ANN indexes, retrieval pipelines, drift and eval harnesses",
        prompt: "Teach the full retrieval-augmented pipeline: chunking strategies with overlap, embedding indexing (HNSW/IVF with recall-vs-latency tradeoffs), reranking, and grounding the answer. Then evaluation: golden datasets, precision/recall@k, hallucination checks, and training/serving drift detection with a PSI worked example.",
        keywords: &["rag", "vector", "retrieval", "hnsw", "drift", "evaluation"],
    },
];
