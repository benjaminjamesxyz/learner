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
    s = s.replace(/([{,]\s*)([a-zA-Z0-9_]+)\s*:/g, '$1"$2":');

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

  function attachDiagramViewer(wrap, stage, title) {
    let scale = 1.0;
    let panX = 0;
    let panY = 0;
    let isPanning = false;
    let startX = 0;
    let startY = 0;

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
      "pre code.language-json, .language-json pre code"
    );
    
    for (const code of blocks) {
      const pre = code.closest("pre");
      if (!pre || pre.dataset.rendered === "1") continue;
      const src = code.textContent;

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
