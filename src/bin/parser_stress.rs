#[path = "../lesson_parse.rs"]
#[allow(dead_code)]
mod lesson_parse;
#[path = "../state.rs"]
#[allow(dead_code)]
mod state;

use std::time::Instant;

fn main() {
    println!("============================================================");
    println!("  EMBEDDED SYSTEMS LEARNER - PARSER & AI GENERATION STRESS  ");
    println!("============================================================");

    let mut total_tests = 0;
    let mut passed_tests = 0;
    let mut failed_tests = 0;

    macro_rules! run_test {
        ($name:expr, $code:expr) => {
            total_tests += 1;
            print!("TEST {:02}: {:<54} ... ", total_tests, $name);
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || -> Result<String, String> { $code },
            ));
            match res {
                Ok(Ok(info)) => {
                    passed_tests += 1;
                    println!("[PASS] {}", info);
                }
                Ok(Err(err)) => {
                    failed_tests += 1;
                    println!("[FAIL/VULN] {}", err);
                }
                Err(_) => {
                    failed_tests += 1;
                    println!("[PANIC] test panicked unexpectedly!");
                }
            }
        };
    }

    // =========================================================================
    // SECTION 1: Truncated JSON streams
    // =========================================================================
    println!("\n--- SECTION 1: Truncated JSON streams ---");

    run_test!("Cut off at single open brace", {
        let raw = "{";
        match lesson_parse::parse_lesson_response(raw, "Truncated") {
            Ok(_) => Err("Expected error on single brace, but got Ok".into()),
            Err(e) => Ok(format!("Correctly rejected with: {}", e)),
        }
    });

    run_test!("Cut off in title key/value", {
        let raw = "{\n  \"title\": \"Direct Memory Access (DMA";
        match lesson_parse::parse_lesson_response(raw, "DMA") {
            Ok(_) => Err("Expected error on cut off title, but got Ok".into()),
            Err(e) => Ok(format!("Correctly rejected: {}", e)),
        }
    });

    run_test!("Cut off in markdown body (no closing brace)", {
        let raw = concat!(
            "{\"title\": \"DMA Controller\", \"summary\": \"Fast transfers\", \"body\": \"# DMA Controller Overview\\n\\n",
            "DMA allows peripherals to transfer data directly to SRAM without CPU intervention. ",
            "This is essential for high-throughput SPI, UART, and ADC sampling.\\n\\n",
            "Key registers:\\n- DMA_CPAR: Peripheral address\\n- DMA_CMAR: Memory address\\n- DMA_CNDTR: Transfer count"
        );
        match lesson_parse::parse_lesson_response(raw, "DMA") {
            Ok(lesson) => Ok(format!(
                "Rescued via fallback! Title: \"{}\", body len: {}",
                lesson.title,
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed to rescue truncated body: {}", e)),
        }
    });

    run_test!("Cut off inside quiz array without closing braces", {
        let raw = r###"{
  "title": "Timers and PWM",
  "summary": "Hardware timers in microcontrollers",
  "body": "# Hardware Timers\n\nTimers count clock ticks up or down using prescalers and reload registers to generate accurate delays, PWM signals, and input capture timestamps.\n\nPrescaler formula: f_timer = f_clk / (PSC + 1).\nAuto-reload sets period.",
  "quiz": [
    { "q": "What register scales clock frequency?", "options": ["ARR", "PSC", "CNT", "CR1"], "answer": 1, "explain": "PSC divides the clock." },
    { "q": "What register sets period?", "options": ["ARR"
"###;
        match lesson_parse::parse_lesson_response(raw, "Timers") {
            Ok(lesson) => Ok(format!(
                "Rescued! Title: \"{}\", quiz count: {}, body len: {}",
                lesson.title,
                lesson.quiz.len(),
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed to rescue truncated quiz stream: {}", e)),
        }
    });

    run_test!("Stream ending mid-string escape", {
        let raw = "{\"title\": \"SPI\", \"summary\": \"Bus\", \"body\": \"# SPI\\n\\nTransferring data with \\\\";
        match lesson_parse::parse_lesson_response(raw, "SPI") {
            Ok(l) => Ok(format!(
                "Rescued trailing backslash stream: \"{}\" (body len {})",
                l.title,
                l.body.len()
            )),
            Err(e) => Ok(format!("Rejected or failed gracefully: {}", e)),
        }
    });

    // =========================================================================
    // SECTION 2: Markdown with unescaped C double quotes
    // =========================================================================
    println!("\n--- SECTION 2: Markdown with unescaped C double quotes ---");

    run_test!("Unescaped printf with format strings in body", {
        let raw = r###"{
  "title": "UART Driver Implementation",
  "summary": "Building a polled UART driver",
  "body": "# UART Driver\n\nHere is the initialization and logging code:\n\n```c\n#include <stdio.h>\nvoid log_debug(void) {\n    printf("UART initialized at baud %d\r\n", 115200);\n    printf("Status: %s\n", "OK");\n}\n```\n\nEnsure peripheral clock is enabled before register access.",
  "quiz": [
    { "q": "Which baud is standard?", "options": ["115200", "9999", "10", "0"], "answer": 0, "explain": "115200 is standard." }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "UART") {
            Ok(lesson) => {
                if lesson.body.contains("printf") {
                    Ok(format!(
                        "Successfully parsed C code with quotes! Title: \"{}\", quiz: {}",
                        lesson.title,
                        lesson.quiz.len()
                    ))
                } else {
                    Err(format!(
                        "Body corrupted or lost C quotes. Body preview: {}",
                        &lesson.body[..lesson.body.len().min(100)]
                    ))
                }
            }
            Err(e) => Err(format!(
                "Failed to parse JSON containing unescaped C printf quotes: {}",
                e
            )),
        }
    });

    run_test!("Unescaped #include header in body", {
        let raw = r###"{
  "title": "Header Includes",
  "summary": "Register definition headers",
  "body": "# Headers\n\nIn embedded C we include register maps:\n```c\n#include "stm32f4xx.h"\n#include "system_stm32f4xx.h"\n```\nAlways verify memory map addresses.",
  "quiz": [
    { "q": "What header provides CMSIS core?", "options": ["stm32f4xx.h", "stdio.h", "math.h", "stdlib.h"], "answer": 0, "explain": "CMSIS header defines peripheral registers." }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "Headers") {
            Ok(lesson) => {
                if lesson.body.contains("#include \"stm32f4xx.h\"") {
                    Ok(format!(
                        "Parsed header includes with quotes! Body len: {}",
                        lesson.body.len()
                    ))
                } else {
                    Err("Parsed, but #include quotes were stripped or damaged".into())
                }
            }
            Err(e) => Err(format!("Failed to parse #include with quotes: {}", e)),
        }
    });

    run_test!("Inline assembly quotes in body", {
        let raw = r###"{
  "title": "Inline Assembly & Memory Barriers",
  "summary": "DMB, DSB, ISB and NOP instructions",
  "body": "# Barriers\n\n```c\nasm volatile ("dmb 0xF" ::: "memory");\nasm volatile ("nop");\n```\nMemory barriers prevent CPU pipeline reordering across DMA boundaries.",
  "quiz": []
}"###;
        match lesson_parse::parse_lesson_response(raw, "Barriers") {
            Ok(lesson) => Ok(format!(
                "Parsed inline assembly with quotes: title \"{}\", body len {}",
                lesson.title,
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed to parse inline asm quotes: {}", e)),
        }
    });

    run_test!("Unescaped double quotes in markdown prose", {
        let raw = r###"{
  "title": "Bit-Banging Protocols",
  "summary": "Software-driven GPIO timing",
  "body": "# Bit Banging\n\nThe technique called "bit-banging" replaces hardware controllers with pure GPIO toggling in software loops. It is often described as "brute force" communication.",
  "quiz": []
}"###;
        match lesson_parse::parse_lesson_response(raw, "BitBanging") {
            Ok(lesson) => Ok(format!(
                "Parsed unescaped prose quotes: title \"{}\", body len {}",
                lesson.title,
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed to parse unescaped prose quotes: {}", e)),
        }
    });

    // =========================================================================
    // SECTION 3: Unicode, emojis, backslashes
    // =========================================================================
    println!("\n--- SECTION 3: Unicode, emojis, backslashes ---");

    run_test!("Emojis and multibyte UTF-8 characters", {
        let raw = r###"{
  "title": "Embedded IoT 🚀 & Sensors ⚡",
  "summary": "Microcontrollers around the globe: 嵌入式系统 / 組込みシステム / Микроконтроллеры",
  "body": "# IoT Sensors 🔬\n\nMicrocontroller devices monitor temperature 🌡️, pressure 🌪️, and vibration 📡.\nMathematical relations: $\tau = R \cdot C$, $\omega = 2\pi f$.\nInternational greetings: 你好, こんにちは, Привет, مرحبا.",
  "quiz": [
    { "q": "Which symbol represents micro? 🔬", "options": ["µ (micro)", "m (milli)", "k (kilo)", "M (mega)"], "answer": 0, "explain": "µ stands for 10^-6." }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "IoT") {
            Ok(lesson) => {
                if lesson.title.contains("🚀")
                    && lesson.body.contains("🌡️")
                    && lesson.body.contains("你好")
                {
                    Ok(format!(
                        "Full UTF-8 preserved! Title: \"{}\", quiz: {}",
                        lesson.title,
                        lesson.quiz.len()
                    ))
                } else {
                    Err("Parsed, but UTF-8 chars were corrupted".into())
                }
            }
            Err(e) => Err(format!("Failed to parse UTF-8 and emojis: {}", e)),
        }
    });

    run_test!("C-style '\\0' null character in markdown C snippet", {
        let raw = r###"{
  "title": "String Null Terminators in C",
  "summary": "Zero-terminated ASCII strings in SRAM",
  "body": "# Null Terminators\n\nIn C strings:\n```c\nchar str[] = {'O', 'K', '\0'};\nif (str[2] == '\0') {\n    return 0;\n}\n```\nMissing '\\0' causes buffer over-read in strlen.",
  "quiz": [
    { "q": "What is the ASCII value of null terminator?", "options": ["0", "32", "48", "255"], "answer": 0, "explain": "'\\0' is numerical byte 0." }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "Strings") {
            Ok(lesson) => Ok(format!(
                "Parsed C snippet containing '\\0'! Body len: {}",
                lesson.body.len()
            )),
            Err(e) => Err(format!("Serde / Sanitize choked on '\\0': {}", e)),
        }
    });

    run_test!("Protocol strings with '\\r\\n' CRLF escapes", {
        let raw = r###"{
  "title": "AT Command Parser",
  "summary": "Modem communication over serial line",
  "body": "# AT Commands\n\nCommand strings must be terminated by carriage-return line-feed:\n```c\nuart_send(\"AT+CWMODE=1\\r\\n\");\n```\nThe modem answers with `\\r\\nOK\\r\\n`.",
  "quiz": []
}"###;
        match lesson_parse::parse_lesson_response(raw, "AT") {
            Ok(lesson) => Ok(format!(
                "Parsed '\\r\\n' escapes successfully: body len {}",
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed on '\\r\\n': {}", e)),
        }
    });

    run_test!("Invalid JSON escape sequences (\\x1B, \\a, \\f)", {
        let raw = "{\n  \"title\": \"VT100 Escape Codes\",\n  \"summary\": \"Serial terminal color sequences\",\n  \"body\": \"# ANSI Colors\\n\\nRed text escape code: \\x1B[31mRed\\x1B[0m\\nBell character: \\a\\nForm feed: \\f\",\n  \"quiz\": []\n}";
        match lesson_parse::parse_lesson_response(raw, "VT100") {
            Ok(lesson) => Ok(format!(
                "Handled invalid escapes gracefully: title \"{}\"",
                lesson.title
            )),
            Err(e) => Err(format!("Choked on raw control/escape sequences: {}", e)),
        }
    });

    // =========================================================================
    // SECTION 4: Empty bodies, missing quiz questions, malformed options
    // =========================================================================
    println!("\n--- SECTION 4: Empty bodies, missing quiz questions, malformed options ---");

    run_test!("Completely empty body string", {
        let raw = r###"{
  "title": "Empty Lesson",
  "summary": "No content",
  "body": "",
  "quiz": []
}"###;
        match lesson_parse::parse_lesson_response(raw, "Empty") {
            Ok(l) => Err(format!(
                "Parsed empty body without error! Got lesson with body len {}",
                l.body.len()
            )),
            Err(e) => Ok(format!("Correctly rejected empty body: {}", e)),
        }
    });

    run_test!("Whitespace-only body string", {
        let raw = r###"{
  "title": "Blank Lesson",
  "summary": "Only spaces and tabs",
  "body": "   \n\t  \n  ",
  "quiz": []
}"###;
        match lesson_parse::parse_lesson_response(raw, "Blank") {
            Ok(l) => Err(format!(
                "Parsed whitespace body without error! Got body len {}",
                l.body.len()
            )),
            Err(e) => Ok(format!("Correctly rejected whitespace body: {}", e)),
        }
    });

    run_test!("Missing quiz field (omitted entirely)", {
        let raw = r###"{
  "title": "Lesson Without Quiz",
  "summary": "Pure reference material",
  "body": "# Reference Guide\n\nThis lesson contains comprehensive reference material without any quiz questions attached."
}"###;
        match lesson_parse::parse_lesson_response(raw, "Reference") {
            Ok(lesson) => {
                if lesson.quiz.is_empty() {
                    Ok(format!(
                        "Succeeded with empty quiz list (0 questions)! Title: \"{}\"",
                        lesson.title
                    ))
                } else {
                    Err("Expected 0 quiz questions".into())
                }
            }
            Err(e) => Err(format!("Failed on missing quiz field: {}", e)),
        }
    });

    run_test!("Malformed quiz questions with missing or empty 'q'", {
        let raw = r###"{
  "title": "Corrupt Quiz Test",
  "summary": "Testing quiz filter",
  "body": "# Valid Lesson Body\n\nThis lesson has a valid body exceeding the minimum threshold required for acceptance.",
  "quiz": [
    { "q": "", "options": ["A", "B"], "answer": 0, "explain": "Empty question text" },
    { "q": "Valid question?", "options": ["Yes", "No"], "answer": 0, "explain": "Valid" },
    { "options": ["X", "Y"], "answer": 1, "explain": "Missing q key" }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "QuizFilter") {
            Ok(lesson) => {
                if lesson.quiz.len() == 1 {
                    Ok(format!("Correctly filtered out 2 malformed questions, retained 1 valid question: \"{}\"", lesson.quiz[0].q))
                } else {
                    Err(format!(
                        "Expected 1 valid question, but got {}",
                        lesson.quiz.len()
                    ))
                }
            }
            Err(e) => Err(format!("Failed on quiz with malformed questions: {}", e)),
        }
    });

    run_test!("Quiz options containing commas inside strings", {
        let raw = r###"{
  "title": "Comma in Options",
  "summary": "Options with commas",
  "body": "# Peripheral Protocols\n\nComparing standard synchronous and asynchronous bus topologies in embedded MCUs.",
  "quiz": [
    {
      "q": "Which buses are synchronous?",
      "options": ["SPI, I2C, and I2S", "UART, RS-232, and RS-485", "CAN, LIN, and FlexRay", "1-Wire, Dallas, and UNI/O"],
      "answer": 0,
      "explain": "SPI and I2C use dedicated clock lines."
    }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "Protocols") {
            Ok(lesson) => {
                if lesson.quiz.len() == 1 {
                    let q = &lesson.quiz[0];
                    if q.options.len() == 4 {
                        Ok(format!(
                            "Correctly preserved 4 options with embedded commas! Opt 0: \"{}\"",
                            q.options[0]
                        ))
                    } else {
                        Err(format!(
                            "Corrupted options array! Expected 4 options, got {}: {:?}",
                            q.options.len(),
                            q.options
                        ))
                    }
                } else {
                    Err("Failed to parse quiz".into())
                }
            }
            Err(e) => Err(format!("Failed to parse lesson: {}", e)),
        }
    });

    run_test!("Quiz answer index out of bounds (answer: 99)", {
        let raw = r###"{
  "title": "Out of Bounds Answer",
  "summary": "Clamping check",
  "body": "# Out of Bounds Quiz\n\nTesting whether answer index is clamped or causes out-of-bounds panics.",
  "quiz": [
    {
      "q": "What is the answer?",
      "options": ["Option 0", "Option 1", "Option 2", "Option 3"],
      "answer": 99,
      "explain": "Answer was index 99."
    }
  ]
}"###;
        match lesson_parse::parse_lesson_response(raw, "OOB") {
            Ok(lesson) => {
                let ans = lesson.quiz[0].answer;
                if ans <= 3 {
                    Ok(format!("Answer clamped safely to {} (max 3)!", ans))
                } else {
                    Err(format!("Answer was not clamped: got {}", ans))
                }
            }
            Err(e) => Err(format!("Failed to parse: {}", e)),
        }
    });

    // =========================================================================
    // SECTION 5: Giant bodies (50,000+ characters)
    // =========================================================================
    println!("\n--- SECTION 5: Giant bodies (50,000+ characters) ---");

    run_test!("Parse giant 60,000 character lesson body", {
        let mut giant_text = String::with_capacity(70_000);
        giant_text.push_str("# Giant Embedded Architecture Specification\n\n");
        for section in 1..=120 {
            giant_text.push_str(&format!(
                "## Section {}: Memory Map and Register Offsets\n\n",
                section
            ));
            giant_text.push_str("The peripheral register block controls configuration, status, interrupt masks, and FIFO queues.\n");
            giant_text.push_str("| Offset | Register | Description | Reset |\n|---|---|---|---|\n");
            giant_text.push_str("| 0x00 | CR1 | Control Register 1 | 0x00000000 |\n");
            giant_text.push_str("| 0x04 | CR2 | Control Register 2 | 0x00000000 |\n");
            giant_text.push_str("| 0x08 | SR  | Status Register    | 0x00000002 |\n");
            giant_text.push_str("| 0x0C | DR  | Data Register      | 0x00000000 |\n\n");
            giant_text.push_str("```c\nvoid configure_section_");
            giant_text.push_str(&section.to_string());
            giant_text.push_str("(void) {\n    REG_CR1 |= (1 << 0);\n}\n```\n\n");
        }
        let char_count = giant_text.len();

        let json_body = giant_text.replace('\n', "\\n").replace('"', "\\\"");
        let raw = format!(
            "{{\"title\": \"Comprehensive MCU Architecture\", \"summary\": \"Deep dive specs\", \"body\": \"{}\", \"quiz\": []}}",
            json_body
        );

        let t0 = Instant::now();
        let res = lesson_parse::parse_lesson_response(&raw, "Giant");
        let elapsed = t0.elapsed();

        match res {
            Ok(lesson) => Ok(format!(
                "Parsed {} chars in {:.2?} (processed {} chars body)",
                char_count,
                elapsed,
                lesson.body.len()
            )),
            Err(e) => Err(format!("Failed to parse giant payload: {}", e)),
        }
    });

    run_test!("Benchmark clean_trailing_commas on 100,000 char payload", {
        let mut huge = String::with_capacity(120_000);
        huge.push_str("[\n");
        for i in 0..2500 {
            huge.push_str(&format!(
                "  {{\"id\": {}, \"name\": \"item_{}\", \"active\": true,}},\n",
                i, i
            ));
        }
        huge.push_str("]\n");

        let t0 = Instant::now();
        let cleaned = lesson_parse::clean_trailing_commas_pub(&huge);
        let elapsed = t0.elapsed();

        Ok(format!(
            "Cleaned {} chars in {:.2?}; trailing commas removed: {}",
            huge.len(),
            elapsed,
            !cleaned.contains(",}")
        ))
    });

    run_test!(
        "Tier 3 Fallback on broken 60,000 character stream with unescaped C code",
        {
            let mut giant_broken = String::with_capacity(70_000);
            giant_broken.push_str("{\n  \"title\": \"Giant Broken C Stream\",\n  \"summary\": \"Giant test\",\n  \"body\": \"# Heading\\n\\n");
            for i in 0..300 {
                giant_broken.push_str(&format!(
                    "printf(\"Debug print iteration %d\\n\", {});\n",
                    i
                ));
            }
            giant_broken.push_str("\",\n  \"quiz\": [\n    {\n      \"q\": \"Did fallback succeed?\",\n      \"options\": [\"Yes\", \"No\", \"Maybe\", \"Partial\"],\n      \"answer\": 0,\n      \"explain\": \"Fallback worked.\"\n    }\n  ]\n}");

            let t0 = Instant::now();
            let res = lesson_parse::parse_lesson_response(&giant_broken, "GiantBroken");
            let elapsed = t0.elapsed();

            match res {
                Ok(lesson) => Ok(format!(
                    "Rescued broken giant payload in {:.2?}! Title: \"{}\", quiz: {}, body len: {}",
                    elapsed,
                    lesson.title,
                    lesson.quiz.len(),
                    lesson.body.len()
                )),
                Err(e) => Err(format!("Failed to rescue broken giant payload: {}", e)),
            }
        }
    );

    // =========================================================================
    // SECTION 6: Edge Cases & Vulnerabilities Discovery
    // =========================================================================
    println!("\n--- SECTION 6: Edge Cases & Vulnerabilities Discovery ---");

    run_test!("Trapped closing brace in epilogue", {
        let raw = "Here is the response:\n{\n  \"title\": \"C Structs\",\n  \"summary\": \"Struct layout\",\n  \"body\": \"# Structs\\n\\n```c\\nstruct Point {\\n    int x;\\n    int y;\\n};\\n```\\nEnd of lesson.\",\n  \"quiz\": []\n}\nExtra trailing text with closing brace: if (err) { abort(); }";
        let t0 = Instant::now();
        let res = lesson_parse::parse_lesson_response(raw, "Structs");
        let elapsed = t0.elapsed();
        match res {
            Ok(l) => Ok(format!(
                "Parsed despite trailing closing brace in epilogue! ({:.2?}) Title: \"{}\"",
                elapsed, l.title
            )),
            Err(e) => Err(format!("Trailing '}}' broke extraction: {}", e)),
        }
    });

    run_test!(
        "'quiz' keyword inside markdown body trips fallback boundary finder",
        {
            let raw = r###"{
  "title": "Quiz Master",
  "summary": "Testing keyword collisions",
  "body": "# Topic with Quiz Inside\n\n```c\nprintf("Here is a sample quiz question in C code");\n```\n\nAlways review before answering the \"quiz\" section.",
  "quiz": [
    { "q": "Real question?", "options": ["A", "B", "C", "D"], "answer": 0, "explain": "Real explanation" }
  ]
}"###;
            match lesson_parse::parse_lesson_response(raw, "QuizTrip") {
                Ok(l) => {
                    if l.quiz.len() == 1 {
                        Ok(format!(
                            "Parsed correctly! Quiz count: {}, body len: {}",
                            l.quiz.len(),
                            l.body.len()
                        ))
                    } else {
                        Err(format!(
                            "Quiz count mismatch: expected 1, got {}",
                            l.quiz.len()
                        ))
                    }
                }
                Err(e) => Err(format!("Keyword collision failed: {}", e)),
            }
        }
    );

    run_test!(
        "Vulnerability: Tier 3 Fallback comma split on quiz options",
        {
            // Here we force Tier 3 by putting broken unescaped C syntax in the body
            let raw = r###"{
  "title": "Broken Body Forcing Fallback",
  "summary": "Fallback trigger",
  "body": "# Broken C Code\n\n```c\nint x = "broken unescaped string";\n```",
  "quiz": [
    {
      "q": "Which are serial protocols?",
      "options": ["SPI, I2C, and UART", "Ethernet, IP, and TCP", "CAN, LIN, and FlexRay", "USB and PCIe"],
      "answer": 0,
      "explain": "SPI, I2C, UART are standard MCU serial buses."
    }
  ]
}"###;
            match lesson_parse::parse_lesson_response(raw, "Tier3Bug") {
                Ok(l) => {
                    let opts = &l.quiz[0].options;
                    if opts.len() == 4 {
                        Ok(format!(
                            "Correctly preserved 4 options without splitting commas: {:?}",
                            opts
                        ))
                    } else {
                        Err(format!("BUG DETECTED: Tier 3 fallback split options on internal commas! Expected 4 options, got {}: {:?}", opts.len(), opts))
                    }
                }
                Err(e) => Err(format!("Parse failed completely: {}", e)),
            }
        }
    );

    run_test!(
        "Vulnerability: Unescaped ASCII control character U+0001 to U+001F",
        {
            // AI occasionally emits ASCII Bell (0x07) or Form Feed (0x0C) or backspace (0x08)
            let raw = format!(
            "{{\"title\": \"Control Characters\", \"summary\": \"Testing\", \"body\": \"# Heading\\n\\nControl char here: {} and continues.\", \"quiz\": []}}",
            '\x07'
        );
            match lesson_parse::parse_lesson_response(&raw, "CtrlChar") {
                Ok(l) => Ok(format!(
                    "Sanitizer handled control char! Title: \"{}\"",
                    l.title
                )),
                Err(e) => Err(format!(
                    "Serde / Sanitizer failed on ASCII control character: {}",
                    e
                )),
            }
        }
    );

    run_test!(
        "Edge Case: Short lesson body (< 50 chars) with syntax error",
        {
            let raw = "{\n  \"title\": \"Quick Note\",\n  \"summary\": \"Short\",\n  \"body\": \"# Note\\n\\nUse \"volatile\" keyword.\",\n  \"quiz\": []\n}";
            match lesson_parse::parse_lesson_response(raw, "Short") {
                Ok(l) => Ok(format!("Parsed short body with quotes: \"{}\"", l.body)),
                Err(e) => Err(format!(
                    "VULNERABILITY: Tier 3 rejects bodies < 50 chars with syntax error: {}",
                    e
                )),
            }
        }
    );

    run_test!(
        "Vulnerability: clean_trailing_commas mutates string literals",
        {
            let raw = r###"{"title": "C Syntax", "summary": "Arrays", "body": "# Enum Syntax\n\nCode: enum State { S_INIT, S_RUN, };", "quiz": []}"###;
            let cleaned = lesson_parse::clean_trailing_commas_pub(raw);
            if cleaned.contains("S_RUN, };") {
                Ok("clean_trailing_commas correctly preserved comma inside string literal".into())
            } else {
                Err(format!("BUG DETECTED: clean_trailing_commas stripped comma inside string literal: '{}'", cleaned))
            }
        }
    );

    println!("\n============================================================");
    println!(
        "  SUMMARY: Total: {} | Passed: {} | Failed: {}",
        total_tests, passed_tests, failed_tests
    );
    println!("============================================================");

    // We do not exit with error code if edge case vulnerabilities were detected,
    // so tests run as an audit tool.
}
