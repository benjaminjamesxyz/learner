// diagram-engine.js: Resilient rendering, repair, pan/zoom, and modal viewer for Mermaid & WaveDrom

(function() {
  function sanitizeMarkdown(body) {
    if (!body) return "";
    const fences = (body.match(/```/g) || []).length;
    if (fences % 2 !== 0) body += "\n```\n";
    return body;
  }

  function repairWaveDrom(src) {
    let s = (src || "").trim();
    s = s.replace(/^```(?:wavedrom|waveform|wave|timing|json)?\s*/i, "").replace(/```\s*$/, "").trim();
    s = s.replace(/\/\/.*$/gm, "");
    s = s.replace(/\/\*[\s\S]*?\*\//g, "");
    s = s.replace(/'/g, '"');
    s = s.replace(/,\s*([}\]])/g, "$1");
    // Quote unquoted keys, but only outside string literals — values like
    // "(00: P2M, 01: M2P)" contain word:colons that must stay literal.
    {
      let out = "";
      let inStr = false;
      for (let i = 0; i < s.length; i++) {
        const ch = s[i];
        out += ch;
        if (ch === '"') { inStr = !inStr; continue; }
        if (!inStr && /[{,\[]/.test(ch)) {
          const m2 = s.slice(i + 1).match(/^(\s*)([a-zA-Z0-9_]+)(\s*:)/);
          if (m2) {
            out += m2[1] + '"' + m2[2] + '"' + m2[3];
            i += m2[0].length - 1;
          }
        }
      }
      s = out;
    }

    let trimmed = s.trim();
    if (trimmed.startsWith("[") && trimmed.endsWith("]")) {
      s = `{"signal": ${trimmed}}`;
    } else if (!trimmed.includes('"signal"') && !trimmed.includes("signal:")) {
      if (trimmed.startsWith("{") && !trimmed.endsWith("}")) {
        s = `{"signal": [${trimmed}]}`;
      } else if (trimmed.startsWith("{") && (trimmed.includes("},{") || trimmed.includes("},\n") || trimmed.includes("},\r\n"))) {
        s = `{"signal": [${trimmed}]}`;
      }
    }

    try {
      return JSON.parse(s);
    } catch {
      let openBraces = (s.match(/{/g) || []).length - (s.match(/}/g) || []).length;
      let openBrackets = (s.match(/\[/g) || []).length - (s.match(/\]/g) || []).length;
      while (openBrackets > 0) { s += "]"; openBrackets--; }
      while (openBraces > 0) { s += "}"; openBraces--; }
      s = s.replace(/,\s*([}\]])/g, "$1");
      return JSON.parse(s);
    }
  }

  function repairBitfield(src) {
    let s = (src || "").trim();
    s = s.replace(/^```(?:bitfield|bit-field|register|reg|packet|header|layout|json)?\s*/i, "").replace(/```\s*$/, "").trim();
    s = s.replace(/\/\/.*$/gm, "");
    s = s.replace(/\/\*[\s\S]*?\*\//g, "");
    s = s.replace(/'/g, '"');
    s = s.replace(/,\s*([}\]])/g, "$1");
    // Quote unquoted keys, but only outside string literals — values like
    // "(00: P2M, 01: M2P)" contain word:colons that must stay literal.
    {
      let out = "";
      let inStr = false;
      for (let i = 0; i < s.length; i++) {
        const ch = s[i];
        out += ch;
        if (ch === '"') { inStr = !inStr; continue; }
        if (!inStr && /[{,\[]/.test(ch)) {
          const m2 = s.slice(i + 1).match(/^(\s*)([a-zA-Z0-9_]+)(\s*:)/);
          if (m2) {
            out += m2[1] + '"' + m2[2] + '"' + m2[3];
            i += m2[0].length - 1;
          }
        }
      }
      s = out;
    }
    let obj = JSON.parse(s);
    if (Array.isArray(obj)) obj = { fields: obj };
    const fields = obj.fields || obj.reg;
    if (!Array.isArray(fields)) throw new Error("bitfield: no fields array");
    obj.fields = fields
      .filter((f) => f && (f.bits || f.b))
      .map((f) => ({ name: f.name || f.n || "-", bits: Math.max(1, f.bits || f.b | 0), attr: f.attr || f.a, desc: f.desc || f.description }));
    if (!obj.fields.length) throw new Error("bitfield: empty fields");
    obj.bits = obj.bits | 0 || (obj.config && obj.config.bits | 0) || 32;
    return obj;
  }

  // Bit-field / packet-header layout renderer. Cells keep their bit proportions but never
  // shrink below MIN_FIELD_W, so a 1-bit field still carries its name; rows wrap at MAX_ROW_W
  // so the SVG renders close to 1:1 and labels stay legible. A legend under the drawing lists
  // every field with its bit range, access and description, so nothing depends on hover.
  function renderBitfield(stage, spec) {
    const NS = "http://www.w3.org/2000/svg";
    const BIT_W = 26, MIN_FIELD_W = 84, MAX_ROW_W = 860, laneH = 64, idxH = 20, pad = 6;
    const laneBits = Math.max(8, spec.bits | 0 || 32);
    // Lay the fields out from bit 0, splitting only fields wider than 32 bits.
    const cells = [];
    let pos = 0;
    for (const f of spec.fields) {
      let lo = pos, remaining = f.bits;
      while (remaining > 0) {
        const take = Math.min(remaining, 32);
        cells.push({ ...f, bits: take, lo, hi: lo + take - 1 });
        lo += take;
        remaining -= take;
      }
      pos += f.bits;
    }
    if (pos < laneBits) cells.push({ name: "-", attr: "rsvd", bits: laneBits - pos, lo: pos, hi: laneBits - 1 });
    // Pack rows from the top bit downward, MSB on the left, each no wider than MAX_ROW_W.
    const rows = [[]];
    let rowW = 0;
    for (let i = cells.length - 1; i >= 0; i--) {
      const c = cells[i];
      const w = Math.max(c.bits * BIT_W, MIN_FIELD_W);
      if (rowW > 0 && rowW + w > MAX_ROW_W) {
        rows.push([]);
        rowW = 0;
      }
      rows[rows.length - 1].push({ ...c, w });
      rowW += w;
    }
    const W = Math.max(...rows.map((r) => r.reduce((n, c) => n + c.w, 0))) + pad * 2;
    const H = rows.length * (idxH + laneH) + pad * 2;
    const el = (tag, attrs, text) => {
      const n = document.createElementNS(NS, tag);
      for (const k in attrs) n.setAttribute(k, attrs[k]);
      if (text != null) n.textContent = text;
      return n;
    };
    const isReserved = (n) => !n || n === "-" || /^r(eserved|svd)/i.test(n);
    const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, style: "width:100%;height:auto;font-family:Inter,'Noto Sans',sans-serif" });
    rows.forEach((row, ri) => {
      const y = pad + ri * (idxH + laneH);
      const top = y + idxH;
      const first = row[0], last = row[row.length - 1];
      svg.appendChild(el("text", { x: pad, y: y + 13, fill: "#9aa7bb", "font-size": 12 }, String(first.hi)));
      svg.appendChild(el("text", { x: W - pad, y: y + 13, fill: "#9aa7bb", "font-size": 12, "text-anchor": "end" }, String(last.lo)));
      let x = pad;
      for (const f of row) {
        const w = f.w;
        const rsvd = isReserved(f.name);
        const rect = el("rect", {
          x, y: top, width: w, height: laneH,
          fill: rsvd ? "#1a212c" : "#2b3648", stroke: "#4b5a70", "stroke-width": 1,
        });
        rect.appendChild(el("title", {}, `${f.name || "?"} [${f.hi}:${f.lo}]${f.attr ? " " + f.attr : ""}${f.desc ? " — " + f.desc : ""}`));
        svg.appendChild(rect);
        let label = rsvd ? "rsvd" : String(f.name);
        let fs = 14;
        const fits = (t, size) => t.length * size * 0.62 <= w - 8;
        if (!fits(label, fs)) fs = 12;
        if (!fits(label, fs)) label = label.slice(0, Math.max(1, Math.floor((w - 8) / (fs * 0.62))) - 1) + "…";
        svg.appendChild(el("text", {
          x: x + w / 2, y: top + laneH / 2 - 2, fill: rsvd ? "#7b879b" : "#e6eaf0",
          "font-size": fs, "font-weight": 600, "text-anchor": "middle",
        }, label));
        svg.appendChild(el("text", {
          x: x + w / 2, y: top + laneH / 2 + 14, fill: "#9aa7bb", "font-size": 10, "text-anchor": "middle",
        }, f.hi === f.lo ? String(f.lo) : `${f.hi}:${f.lo}`));
        if (f.attr && !rsvd) {
          svg.appendChild(el("text", {
            x: x + w - 4, y: top + 12, fill: "#9aa7bb", "font-size": 9, "text-anchor": "end",
          }, String(f.attr)));
        }
        x += w;
      }
    });
    stage.appendChild(svg);

    // Legend: one row per source field. Field text goes in via textContent, never HTML.
    const legend = document.createElement("table");
    legend.className = "bf-legend";
    legend.innerHTML = `<thead><tr>${["Bits", "Field", "Access", "Description"].map((t) => `<th>${t}</th>`).join("")}</tr></thead>`;
    const body = document.createElement("tbody");
    const td = (t) => {
      const d = document.createElement("td");
      d.textContent = t;
      return d;
    };
    let lo = 0;
    for (const f of spec.fields) {
      const hi = lo + f.bits - 1;
      const tr = document.createElement("tr");
      if (isReserved(f.name)) tr.className = "rsvd";
      tr.append(
        td(hi === lo ? String(lo) : `${hi}:${lo}`),
        td(isReserved(f.name) ? "Reserved" : String(f.name)),
        td(f.attr || ""),
        td(f.desc || ""),
      );
      body.appendChild(tr);
      lo += f.bits;
    }
    legend.appendChild(body);
    stage.after(legend);
  }

  function repairMermaid(src) {
    if (!src || !src.trim()) return "";
    let cleanSrc = src.trim();
    cleanSrc = cleanSrc.replace(/^```(?:mermaid)?\s*/i, "").replace(/```\s*$/, "").trim();

    let lines = cleanSrc.split("\n");
    const knownHeaders = /^\s*(graph|flowchart|sequenceDiagram|stateDiagram|classDiagram|erDiagram|gantt|pie|gitGraph|C4Context|mindmap|timeline|quadrantChart|xychart|block)/i;
    const firstNonEmpty = lines.find((l) => l.trim().length > 0) || "";
    if (!knownHeaders.test(firstNonEmpty)) {
      lines.unshift("flowchart TD");
    }

    let fixed = [];
    let isSeq = false;
    let inSubgraph = 0;

    for (let rawLine of lines) {
      let line = rawLine;
      let l = line.trim();
      if (!l) { fixed.push(line); continue; }

      if (/^\s*sequenceDiagram/i.test(l)) isSeq = true;
      if (/^\s*subgraph/i.test(l)) inSubgraph++;
      if (/^\s*end\s*$/i.test(l)) inSubgraph = Math.max(0, inSubgraph - 1);

      // Drop truncated/dangling arrows without targets: "A -->"
      if (/(-->|---|-.->|==>|\->|\->>)\s*$/.test(l)) continue;

      if (isSeq) {
        // `participant X as "Label"` renders quotes literally — strip them.
        line = line.replace(/^(\s*(?:participant|actor)\s+\S+\s+as\s+)"([^"]*)"$/i, "$1$2");
        const colonIdx = l.indexOf(":");
        if (colonIdx !== -1) {
          const prefix = l.slice(0, colonIdx + 1);
          let msg = l.slice(colonIdx + 1);
          msg = msg.replace(/->>/g, "→").replace(/-->>/g, "⇢").replace(/->/g, "→").replace(/-->/g, "⇢");
          msg = msg.replace(/;/g, " — ");
          msg = msg.replace(/([^\w&])>([^\w&])/g, "$1gt$2").replace(/([^\w&])<([^\w&])/g, "$1lt$2");
          line = line.slice(0, line.indexOf(l)) + prefix + msg;
        }
      } else {
        // Quoted inline labels glued to arrows: `A -.-"text"--> B` is invalid
        // mermaid; convert to the pipe form `A -.->|"text"| B`.
        line = line.replace(/-\.-\s*"([^"]*)"\s*-{1,2}>/g, '-.->|"$1"|');
        line = line.replace(/--\s*"([^"]*)"\s*->/g, '-->|"$1"|');
        // Fix link labels: --- |text| -> ---|"text"|
        line = line.replace(/(-->|---|-.->|==>)\s*\|([^|]+)\|/g, (match, arrow, text) => {
          let clean = text.trim().replace(/^"/, "").replace(/"$/, "").replace(/"/g, "'").replace(/;/g, " ");
          return `${arrow}|"${clean}"|`;
        });
        // Fix unquoted node labels with special chars: A[foo: bar (baz)] -> A["foo: bar (baz)"]
        line = line.replace(/([a-zA-Z0-9_-]+)\[([^\]"\n]*[\(\)\{\}\:\>\<\\/][^\]"\n]*)\]/g, (match, id, label) => {
          const clean = label.trim().replace(/"/g, "'");
          return `${id}["${clean}"]`;
        });
        line = line.replace(/\\+\s*$/, "");
        if (line.includes('{"') && !line.includes('"}')) {
          line = line + '"}';
        } else if (line.includes('{') && !line.includes('}')) {
          line = line + '}';
        }
        if (line.includes('["') && !line.includes('"]')) {
          line = line + '"]';
        } else if (line.includes('[') && !line.includes(']')) {
          line = line + ']';
        }
        if (line.includes('("') && !line.includes('")')) {
          line = line + '")';
        } else if (line.includes('(') && !line.includes(')')) {
          line = line + ')';
        }
      }
      fixed.push(line);
    }

    while (inSubgraph > 0) {
      fixed.push("    end");
      inSubgraph--;
    }

    return fixed.join("\n");
  }

  function ensureDiagramModal() {
    let modal = document.getElementById("diagram-modal");
    if (!modal) {
      modal = document.createElement("dialog");
      modal.id = "diagram-modal";
      modal.innerHTML = `
        <div class="dm-wrap">
          <div class="dm-head">
            <span id="dm-title">Diagram Inspector</span>
            <button type="button" id="btn-close-dm" class="ghost" aria-label="Close modal">✕</button>
          </div>
          <div id="dm-body" class="dm-body"></div>
        </div>
      `;
      document.body.appendChild(modal);
    }
    return modal;
  }

  function openDiagramModal(svgEl, title) {
    if (!svgEl) return;
    const modal = ensureDiagramModal();
    const titleEl = document.getElementById("dm-title");
    if (titleEl) titleEl.textContent = title || "Diagram Inspector";
    const body = document.getElementById("dm-body");
    body.innerHTML = "";
    const clone = svgEl.cloneNode(true);
    clone.style.transform = "none";
    body.appendChild(clone);
    modal.showModal();

    let mScale = 1.0;
    let mPanX = 0;
    let mPanY = 0;
    let mPanning = false;
    let mStartX = 0;
    let mStartY = 0;

    function mUpdate() {
      clone.style.transform = `translate(${mPanX}px, ${mPanY}px) scale(${mScale})`;
    }

    body.onwheel = (e) => {
      e.preventDefault();
      const factor = e.deltaY < 0 ? 1.15 : 0.85;
      mScale = Math.min(Math.max(mScale * factor, 0.4), 6.0);
      mUpdate();
    };

    body.onmousedown = (e) => {
      if (e.button !== 0) return;
      mPanning = true;
      mStartX = e.clientX - mPanX;
      mStartY = e.clientY - mPanY;
      body.classList.add("panning");
      e.preventDefault();
    };

    const onModalMove = (e) => {
      if (!mPanning) return;
      mPanX = e.clientX - mStartX;
      mPanY = e.clientY - mStartY;
      mUpdate();
    };

    const onModalUp = () => {
      if (mPanning) {
        mPanning = false;
        body.classList.remove("panning");
      }
    };
    window.addEventListener("mousemove", onModalMove);
    window.addEventListener("mouseup", onModalUp);

    const onModalTouchStart = (e) => {
      if (e.touches.length === 1) {
        mPanning = true;
        mStartX = e.touches[0].clientX - mPanX;
        mStartY = e.touches[0].clientY - mPanY;
        body.classList.add("panning");
      } else if (e.touches.length === 2) {
        mPanning = false;
        mTouchStartDist = Math.hypot(
          e.touches[0].clientX - e.touches[1].clientX,
          e.touches[0].clientY - e.touches[1].clientY
        );
      }
    };

    const onModalTouchMove = (e) => {
      if (e.touches.length === 1 && mPanning) {
        mPanX = e.touches[0].clientX - mStartX;
        mPanY = e.touches[0].clientY - mStartY;
        mUpdate();
        if (e.cancelable) e.preventDefault();
      } else if (e.touches.length === 2 && mTouchStartDist > 0) {
        const dist = Math.hypot(
          e.touches[0].clientX - e.touches[1].clientX,
          e.touches[0].clientY - e.touches[1].clientY
        );
        const factor = dist / mTouchStartDist;
        mScale = Math.min(Math.max(mScale * factor, 0.4), 6.0);
        mTouchStartDist = dist;
        mUpdate();
        if (e.cancelable) e.preventDefault();
      }
    };

    const onModalTouchEnd = () => {
      mPanning = false;
      mTouchStartDist = 0;
      body.classList.remove("panning");
    };

    let mTouchStartDist = 0;
    body.addEventListener("touchstart", onModalTouchStart, { passive: true });
    body.addEventListener("touchmove", onModalTouchMove, { passive: false });
    body.addEventListener("touchend", onModalTouchEnd);

    const cleanupModalListeners = () => {
      window.removeEventListener("mousemove", onModalMove);
      window.removeEventListener("mouseup", onModalUp);
      // dm-body persists across modal opens; remove touch handlers to avoid accumulation
      body.removeEventListener("touchstart", onModalTouchStart);
      body.removeEventListener("touchmove", onModalTouchMove);
      body.removeEventListener("touchend", onModalTouchEnd);
    };

    modal.addEventListener("close", cleanupModalListeners, { once: true });

    const closeBtn = document.getElementById("btn-close-dm");
    if (closeBtn) {
      closeBtn.onclick = () => {
        cleanupModalListeners();
        modal.close();
      };
    }
  }

  // Scale a drawing to the stage width without measuring it (the lesson body may still be
  // hidden at this point): the browser resolves the percentage at layout time. A small
  // diagram is blown up at most MAX_UPSCALE so a short flowchart does not become a poster.
  // MIN_SCALE keeps wide diagrams (sequence charts) at least at 80% of natural size —
  // smaller than that the labels stop being readable; they pan horizontally instead.
  const MAX_UPSCALE = 1.5;
  const MIN_SCALE = 0.8;
  function fitToStage(stage) {
    const svg = stage.querySelector("svg");
    if (!svg) return;
    const vb = (svg.getAttribute("viewBox") || "").trim().split(/[\s,]+/).map(Number);
    if (vb.length !== 4 || !(vb[2] > 0)) return;
    svg.removeAttribute("width");
    svg.removeAttribute("height");
    svg.style.width = "100%";
    svg.style.maxWidth = `min(100%, ${Math.round(vb[2] * MAX_UPSCALE)}px)`;
    svg.style.minWidth = `${Math.round(vb[2] * MIN_SCALE)}px`;
    svg.style.height = "auto";
  }

  function attachDiagramViewer(wrap, stage, title) {
    let scale = 1.0;
    let panX = 0;
    let panY = 0;
    let isPanning = false;
    let startX = 0;
    let startY = 0;
    fitToStage(stage);
    function updateTransform() {
      const svg = stage.querySelector("svg");
      if (!svg) return;
      svg.style.transform = `translate(${panX}px, ${panY}px) scale(${scale})`;
    }

    const tb = document.createElement("div");
    tb.className = "diagram-toolbar";
    tb.innerHTML = `
      <button type="button" class="dt-btn" data-act="zoom-in" title="Zoom In (+)">+</button>
      <button type="button" class="dt-btn" data-act="reset" title="Reset Zoom">⟲</button>
      <button type="button" class="dt-btn" data-act="zoom-out" title="Zoom Out (−)">−</button>
      <button type="button" class="dt-btn" data-act="modal" title="Inspect Fullscreen">⛶</button>
    `;
    tb.onclick = (e) => {
      e.stopPropagation();
      const btn = e.target.closest("button");
      if (!btn) return;
      const act = btn.dataset.act;
      if (act === "zoom-in") {
        scale = Math.min(scale * 1.3, 4.0);
        updateTransform();
      } else if (act === "zoom-out") {
        scale = Math.max(scale / 1.3, 0.5);
        updateTransform();
      } else if (act === "reset") {
        scale = 1.0;
        panX = 0;
        panY = 0;
        updateTransform();
      } else if (act === "modal") {
        openDiagramModal(stage.querySelector("svg"), title);
      }
    };
    wrap.appendChild(tb);

    stage.addEventListener("wheel", (e) => {
      if (e.ctrlKey || e.metaKey || scale > 1.05) {
        e.preventDefault();
        const factor = e.deltaY < 0 ? 1.15 : 0.85;
        scale = Math.min(Math.max(scale * factor, 0.4), 4.5);
        updateTransform();
      }
    }, { passive: false });

    stage.addEventListener("mousedown", (e) => {
      if (e.button !== 0 || (scale <= 1.05 && panX === 0 && panY === 0)) return;
      isPanning = true;
      startX = e.clientX - panX;
      startY = e.clientY - panY;
      stage.classList.add("panning");
      // Register drag listeners only while panning: avoids one permanent window pair per rendered diagram
      window.addEventListener("mousemove", onMove);
      window.addEventListener("mouseup", onUp);
      e.preventDefault();
    });

    const onMove = (e) => {
      if (!isPanning) return;
      panX = e.clientX - startX;
      panY = e.clientY - startY;
      updateTransform();
    };

    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      if (isPanning) {
        isPanning = false;
        stage.classList.remove("panning");
      }
    };

    let touchStartDist = 0;
    stage.addEventListener("touchstart", (e) => {
      if (e.touches.length === 1) {
        if (scale > 1.05 || panX !== 0 || panY !== 0) {
          isPanning = true;
          startX = e.touches[0].clientX - panX;
          startY = e.touches[0].clientY - panY;
          stage.classList.add("panning");
        }
      } else if (e.touches.length === 2) {
        isPanning = false;
        touchStartDist = Math.hypot(
          e.touches[0].clientX - e.touches[1].clientX,
          e.touches[0].clientY - e.touches[1].clientY
        );
      }
    }, { passive: true });

    stage.addEventListener("touchmove", (e) => {
      if (e.touches.length === 1 && isPanning) {
        panX = e.touches[0].clientX - startX;
        panY = e.touches[0].clientY - startY;
        updateTransform();
        if (e.cancelable) e.preventDefault();
      } else if (e.touches.length === 2 && touchStartDist > 0) {
        const dist = Math.hypot(
          e.touches[0].clientX - e.touches[1].clientX,
          e.touches[0].clientY - e.touches[1].clientY
        );
        const factor = dist / touchStartDist;
        scale = Math.min(Math.max(scale * factor, 0.4), 4.5);
        touchStartDist = dist;
        updateTransform();
        if (e.cancelable) e.preventDefault();
      }
    }, { passive: false });

    stage.addEventListener("touchend", () => {
      isPanning = false;
      touchStartDist = 0;
      stage.classList.remove("panning");
    });

    stage.addEventListener("dblclick", () => {
      scale = 1.0;
      panX = 0;
      panY = 0;
      updateTransform();
    });
  }

  function renderDiagramError(wrap, type, rawCode) {
    wrap.className = "diagram-wrap diagram-error-card";
    const escape = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
    wrap.innerHTML = `
      <div class="dec-head">
        <span class="dec-badge">⚠️ Diagram syntax issue</span>
      </div>
      <pre class="dec-code"><code>${escape(rawCode)}</code></pre>
    `;
  }
  let mmdCount = 0;
  let wdCount = 0;
  async function enhanceDiagrams(container) {
    if (!container) return;

    // Ensure WaveSkin.default points to WaveSkin.dark
    if (window.WaveSkin && !window.WaveSkin.default && window.WaveSkin.dark) {
      window.WaveSkin.default = window.WaveSkin.dark;
    }

    const blocks = container.querySelectorAll(
      "pre code.language-mermaid, pre code.language-wavedrom, pre code.language-waveform, pre code.language-wave, pre code.language-timing, " +
      ".language-mermaid pre code, .language-wavedrom pre code, .language-waveform pre code, .language-wave pre code, .language-timing pre code, " +
      "pre code.language-bitfield, .language-bitfield pre code, " +
      "pre code.language-json, .language-json pre code"
    );
    
    for (const code of blocks) {
      const pre = code.closest("pre");
      if (!pre || pre.dataset.rendered === "1") continue;
      const src = code.textContent;

      const isBf = code.classList.contains("language-bitfield")
        || pre.parentElement?.classList.contains("language-bitfield");
      if (isBf) {
        pre.dataset.rendered = "1";
        const wrap = document.createElement("div");
        wrap.className = "diagram-wrap bitfield";
        const stage = document.createElement("div");
        stage.className = "diagram-stage";
        wrap.appendChild(stage);
        pre.replaceWith(wrap);
        try {
          const spec = repairBitfield(src);
          renderBitfield(stage, spec);
          attachDiagramViewer(wrap, stage, "Bit-Field / Layout Diagram");
        } catch (e) {
          console.error("bitfield render failed:", e);
          renderDiagramError(wrap, "bitfield", src);
        }
        continue;
      }

      const isWdClass = code.classList.contains("language-wavedrom")
        || code.classList.contains("language-waveform")
        || code.classList.contains("language-wave")
        || code.classList.contains("language-timing")
        || pre.parentElement?.classList.contains("language-wavedrom")
        || pre.parentElement?.classList.contains("language-waveform");
      const isJsonSignal = (code.classList.contains("language-json") || pre.parentElement?.classList.contains("language-json"))
        && (src.includes('"signal"') || src.includes("signal:"));
      const isWd = isWdClass || isJsonSignal;
      if (isWd) {
        if (!window.WaveDrom || !window.WaveSkin) {
          // Scripts still loading, do not mark as rendered, retry shortly
          setTimeout(() => enhanceDiagrams(container), 80);
          return;
        }
        pre.dataset.rendered = "1";
        const wrap = document.createElement("div");
        wrap.className = "diagram-wrap wavedrom";
        const stage = document.createElement("div");
        stage.className = "diagram-stage";
        const wid = `wd-${Date.now().toString(36)}-`;
        stage.id = wid + wdCount;
        wrap.appendChild(stage);
        pre.replaceWith(wrap);
        try {
          const obj = repairWaveDrom(src);
          if (!obj.config) obj.config = {};
          if (!obj.config.skin && window.WaveSkin?.dark) obj.config.skin = "dark";
          window.WaveDrom.RenderWaveForm(wdCount, obj, wid);
          stage.querySelectorAll("rect").forEach((r) => {
            if (parseFloat(r.getAttribute("width") || 0) > 200) r.style.fill = "transparent";
          });
          attachDiagramViewer(wrap, stage, obj?.head?.text || "Timing / Waveform Diagram");
          wdCount++;
        } catch (e) {
          console.error("wavedrom render failed:", e);
          renderDiagramError(wrap, "wavedrom", src);
        }
        continue;
      }

      // Mermaid diagram
      if (window.mermaid) {
        pre.dataset.rendered = "1";
        const wrap = document.createElement("div");
        wrap.className = "diagram-wrap mermaid";
        const stage = document.createElement("div");
        stage.className = "diagram-stage";
        wrap.appendChild(stage);

        let rendered = false;
        const candidates = [repairMermaid(src), src];
        for (const candidate of candidates) {
          const id = `mmd-${Date.now().toString(36)}-${mmdCount++}`;
          try {
            const res = await window.mermaid.render(id, candidate);
            const svg = typeof res === "string" ? res : res.svg;
            stage.innerHTML = svg;
            attachDiagramViewer(wrap, stage, "Flowchart / Sequence Diagram");
            pre.replaceWith(wrap);
            rendered = true;
            break;
          } catch (e) {
            const el = document.getElementById(id);
            if (el) el.remove();
          }
        }
        if (!rendered) {
          console.warn("mermaid render failed even after auto-repair:", src);
          renderDiagramError(wrap, "mermaid", src);
          pre.replaceWith(wrap);
        }
      }
    }
  }

  // Export to window
  window.repairMermaid = repairMermaid;
  window.repairWaveDrom = repairWaveDrom;
  window.enhanceDiagrams = enhanceDiagrams;
  window.attachDiagramViewer = attachDiagramViewer;
  window.openDiagramModal = openDiagramModal;
})();
