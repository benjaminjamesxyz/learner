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
            i += m2[0].length;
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
            i += m2[0].length;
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
    const BIT_W = 26, MIN_FIELD_W = 100, MAX_ROW_W = 860, laneH = 64, idxH = 22, pad = 6, rowGap = 8;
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
    const H = rows.length * (idxH + laneH + rowGap) - rowGap + pad * 2;
    const el = (tag, attrs, text) => {
      const n = document.createElementNS(NS, tag);
      for (const k in attrs) n.setAttribute(k, attrs[k]);
      if (text != null) n.textContent = text;
      return n;
    };
    const isReserved = (n) => !n || n === "-" || /^r(eserved|svd)/i.test(n);
    const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, style: "width:100%;height:auto;font-family:Inter,'Noto Sans',sans-serif" });
    rows.forEach((row, ri) => {
      const y = pad + ri * (idxH + laneH + rowGap);
      const top = y + idxH;
      const first = row[0], last = row[row.length - 1];
      svg.appendChild(el("text", { x: pad, y: y + 15, fill: "#9aa7bb", "font-size": 12 }, String(first.hi)));
      svg.appendChild(el("text", { x: W - pad, y: y + 15, fill: "#9aa7bb", "font-size": 12, "text-anchor": "end" }, String(last.lo)));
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
        let fs = 13;
        const fits = (t, size) => t.length * size * 0.72 <= w - 6;
        if (!fits(label, fs)) fs = 11;
        if (!fits(label, fs)) label = label.slice(0, Math.max(1, Math.floor((w - 6) / (fs * 0.72))) - 1) + "…";
        svg.appendChild(el("text", {
          x: x + w / 2, y: top + laneH / 2 - 2, fill: rsvd ? "#7b879b" : "#e6eaf0",
          "font-size": fs, "font-weight": 600, "text-anchor": "middle",
        }, label));
        const idx = f.hi === f.lo ? String(f.lo) : `${f.hi}:${f.lo}`;
        svg.appendChild(el("text", {
          x: x + w / 2, y: top + laneH / 2 + 14, fill: "#9aa7bb", "font-size": 10, "text-anchor": "middle",
        }, f.attr && !rsvd ? `${f.attr} · ${idx}` : idx));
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

  // Repair a ```circuit block: strip fences/comments, fix smart quotes and trailing
  // commas, quote unquoted keys, extract the outermost JSON object.
  // netlistToParts: compile a SPICE-style netlist into turtle parts using the
  // classic ladder layout (source left, series chain on the top rail, elements
  // to ground hanging as parallel rungs, bottom rail tying them together).
  // Returns null for topologies outside ladder form (transistors, bridges) so
  // the caller can fall back to the turtle parts DSL.
  function netlistToParts(rows) {
    const TYPE = { R:'resistor', C:'capacitor', L:'inductor', D:'diode', LED:'led', Z:'zener',
                   V:'battery', BAT:'battery', S:'switch', SW:'switch', F:'fuse', LAMP:'lamp', RL:'resistor' };
    const kindOf = (ref) => {
      for (let len = 4; len >= 1; len--) {
        const k = TYPE[ref.slice(0, len)];
        if (k) return k;
      }
      return null;
    };
    const GND = new Set(['g', 'gnd', '0', 'ground']);
    const isG = (n) => GND.has(String(n).toLowerCase());
    let srcEdge = null;
    const edges = [];
    for (const r of rows) {
      if (!Array.isArray(r) || r.length < 3) return null;
      const ref = String(r[0]);
      const kind = kindOf(ref);
      if (!kind) return null;
      const edge = { ref, kind, a: r[1], b: r[2], label: [ref, r[3]].filter(Boolean).join(' ') };
      if (kind === 'battery') { if (srcEdge) return null; srcEdge = edge; }
      else edges.push(edge);
    }
    if (!srcEdge || !edges.length) return null;
    // battery + terminal is the top node, the other terminal the ground rail
    const top = isG(srcEdge.b) ? srcEdge.a : srcEdge.b;
    const gnd = isG(srcEdge.b) ? srcEdge.b : srcEdge.a;
    const adj = new Map();
    for (const e of edges) {
      if (isG(e.a) || isG(e.b)) continue;
      for (const [from, to] of [[e.a, e.b], [e.b, e.a]]) {
        if (!adj.has(from)) adj.set(from, []);
        adj.get(from).push({ to, edge: e });
      }
    }
    const chainNodes = [top];
    const seriesEdges = [];
    const used = new Set();
    let node = top;
    while (true) {
      const outs = (adj.get(node) || []).filter(o => !used.has(o.edge.ref));
      if (!outs.length) break;
      if (outs.length > 1) return null;
      const o = outs[0];
      used.add(o.edge.ref);
      seriesEdges.push(o.edge);
      chainNodes.push(o.to);
      node = o.to;
    }
    const rungs = [];
    for (const e of edges) {
      if (used.has(e.ref)) continue;
      const other = isG(e.a) ? e.b : (isG(e.b) ? e.a : null);
      if (other === null) return null;
      const idx = chainNodes.indexOf(other);
      if (idx < 0) return null;
      rungs.push({ idx, edge: e });
    }
    const parts = [];
    parts.push({ t: 'battery', dir: 'down', len: 2, label: srcEdge.label });
    parts.push({ t: 'move', to: [0, 0] });
    const rungXs = [];
    let pen = 0;
    for (let i = 1; i < chainNodes.length; i++) {
      const e = seriesEdges[i - 1];
      pen += 2;
      parts.push({ t: e.kind, dir: 'right', len: 2, label: e.label });
      const rungSet = rungs.filter(r => r.idx === i);
      for (let k = 0; k < rungSet.length; k++) {
        const rx = pen + k * 2;
        parts.push({ t: 'dot' });
        parts.push({ t: 'move', to: [rx, 0] });
        parts.push({ t: rungSet[k].edge.kind, dir: 'down', len: 2, label: rungSet[k].edge.label });
        parts.push({ t: 'move', to: [rx, 0] });
        rungXs.push(rx);
        pen = rx;
      }
    }
    const maxX = pen;
    parts.push({ t: 'move', to: [0, 2] });
    parts.push({ t: 'wire', dir: 'right', len: maxX });
    for (const rx of rungXs) parts.push({ t: 'dot', to: [rx, 2] });
    parts.push({ t: 'move', to: [0, 0] });
    return { parts, autoClose: false };
  }

  function repairCircuit(src) {
    let s = (src || "").trim();
    s = s.replace(/^```(?:circuit|schematic|circ)?\s*/i, "").replace(/```\s*$/, "").trim();
    s = s.replace(/\/\/.*$/gm, "");
    s = s.replace(/\/\*[\s\S]*?\*\//g, "");
    s = s.replace(/'/g, '"');
    s = s.replace(/,\s*([}\]])/g, "$1");
    const a = s.indexOf("{"), b = s.lastIndexOf("}");
    if (a < 0 || b <= a) throw new Error("circuit: no JSON object found");
    s = s.slice(a, b + 1);
    // quote unquoted keys (outside string literals), same as repairBitfield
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
            i += m2[0].length;
          }
        }
      }
      s = out;
    }
    const obj = JSON.parse(s);
    // netlist form: {"netlist":[["R1","a","b","1k"],...]} -> compile to ladder
    // parts. Topologies outside ladder form return null; only then require the
    // turtle parts array (transistor circuits etc.).
    if (Array.isArray(obj.netlist) && obj.netlist.length) {
      const compiled = netlistToParts(obj.netlist);
      if (!compiled) {
        throw new Error("circuit: netlist outside ladder form (transistor/bridge) — use the parts form");
      }
      return compiled;
    }
    const parts = obj.parts || obj.components;
    if (!Array.isArray(parts) || !parts.length) throw new Error("circuit: no parts array");
    obj.parts = parts
      .filter((p) => p && (p.t || p.type))
      .map((p) => ({
        t: String(p.t || p.type || "wire").toLowerCase(),
        dir: String(p.dir || "").toLowerCase(),
        len: p.len,
        to: Array.isArray(p.to) && p.to.length === 2 ? p.to : null,
        label: String(p.label || p.value || "").replace(/^\s*\+\s*/, ""),
      }));
    if (!obj.parts.length) throw new Error("circuit: empty parts");
    return obj;
  }

  // Circuit schematic renderer. Turtle/path model: parts chain from the current
  // point, "dir" is sticky, "len" is grid units (default 2), "to":[x,y] draws a
  // straight wire to that grid point. ground/dot do not advance. Junction dots
  // are drawn automatically where three or more endpoints meet.
  function renderCircuit(stage, spec) {
    const NS = "http://www.w3.org/2000/svg";
    const U = 44; // px per grid unit
    const DELTA = { right: [1, 0], left: [-1, 0], up: [0, -1], down: [0, 1] };
    const DEG = { right: 0, down: 90, left: 180, up: 270 };
    const STUB = 10; // px of bare wire between a node and its symbol body
    const sx0 = Array.isArray(spec.start) ? spec.start[0] : 2;
    const sy0 = Array.isArray(spec.start) ? spec.start[1] : 1;
    let x = sx0;
    let y = sy0;
    let dir = "right";
    const wires = [];   // {x1,y1,x2,y2}
    const symbols = []; // {mx,my,deg,t,label}
    const grounds = []; // {gx,gy}
    const forcedDots = new Set();
    const visits = new Map();
    const bump = (gx, gy) => {
      const k = gx + "," + gy;
      visits.set(k, (visits.get(k) || 0) + 1);
    };
    for (const p of spec.parts) {
      if (p.t === "ground" || p.t === "gnd" || p.t === "earth") {
        grounds.push({ gx: x, gy: y, label: p.label });
        bump(x, y);
        continue;
      }
      if (p.t === "dot" || p.t === "node" || p.t === "junction") {
        forcedDots.add(x + "," + y);
        bump(x, y);
        continue;
      }
      let p1;
      if (p.t === "move" || p.t === "jump") {
        // teleport the pen: no wire, no symbol
        dir = p.to[0] === x ? (p.to[1] > y ? "down" : "up") : (p.to[0] > x ? "right" : "left");
        x = p.to[0]; y = p.to[1];
        continue;
      }
      if (p.to) {
        p1 = [p.to[0], p.to[1]];
        dir = p1[0] === x ? (p1[1] > y ? "down" : "up") : (p1[0] > x ? "right" : "left");
      } else {
        const d = DELTA[p.dir] ? p.dir : dir;
        const len = Math.max(1, p.len | 0 || 2);
        const dx = DELTA[d][0], dy = DELTA[d][1];
        p1 = [x + dx * len, y + dy * len];
        dir = d;
      }
      bump(x, y);
      bump(p1[0], p1[1]);
      const mx = (x + p1[0]) / 2, my = (y + p1[1]) / 2;
      const isWire = t => t === "wire" || t === "w" || t === "move" || t === "line";
      if (isWire(p.t)) {
        wires.push({ x1: x, y1: y, x2: p1[0], y2: p1[1] });
      } else {
        // bare stubs at both ends keep symbols from touching the nodes
        const fx = DELTA[dir][0], fy = DELTA[dir][1];
        wires.push({ x1: x, y1: y, x2: mx - fx * STUB / U, y2: my - fy * STUB / U });
        wires.push({ x1: mx + fx * STUB / U, y1: my + fy * STUB / U, x2: p1[0], y2: p1[1] });
        symbols.push({ mx, my, deg: DEG[dir], t: p.t, label: p.label, vert: dir === "up" || dir === "down" });
      }
      x = p1[0]; y = p1[1];
    }
    // Auto-close: educational circuits are loops. If the path does not return
    // to its start, route a return wire around the left edge (3 segments) so
    // the schematic reads as a complete circuit. opt-out: autoClose:false.
    const unclosed = x !== sx0 || y !== sy0;
    const returnWires = [];
    if (unclosed && spec.autoClose !== false) {
      const allX = [];
      wires.forEach((w) => { allX.push(w.x1, w.x2); });
      symbols.forEach((s) => allX.push(s.mx));
      const railX = Math.min(...allX, sx0) - 2;
      returnWires.push({ x1: x, y1: y, x2: railX, y2: y });
      if (y !== sy0) returnWires.push({ x1: railX, y1: y, x2: railX, y2: sy0 });
      returnWires.push({ x1: railX, y1: sy0, x2: sx0, y2: sy0 });
    }
    const allPts = [];
    wires.forEach((w) => { allPts.push([w.x1, w.y1], [w.x2, w.y2]); });
    symbols.forEach((s) => allPts.push([s.mx, s.my]));
    grounds.forEach((g) => allPts.push([g.gx, g.gy]));
    returnWires.forEach((w) => { allPts.push([w.x1, w.y1], [w.x2, w.y2]); });
    let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
    for (const [px, py] of allPts) {
      minX = Math.min(minX, px); minY = Math.min(minY, py);
      maxX = Math.max(maxX, px); maxY = Math.max(maxY, py);
    }
    // vertical elements place labels to the right — reserve room for the text
    if (symbols.some((s) => s.label && (s.deg === 90 || s.deg === 270))) maxX += 2.4;
    const PAD = 70;
    const w0 = (maxX - minX) * U + PAD * 2 || PAD * 2;
    const h0 = (maxY - minY) * U + PAD * 2 || PAD * 2;
    const px = (gx) => (gx - minX) * U + PAD;
    const py = (gy) => (gy - minY) * U + PAD;
    const el = (tag, attrs) => {
      const e = document.createElementNS(NS, tag);
      for (const k in attrs) e.setAttribute(k, attrs[k]);
      return e;
    };
    const svg = el("svg", {
      viewBox: `0 0 ${w0} ${h0}`, width: Math.min(w0, 640), class: "circuit-svg",
      style: "max-width:100%;height:auto;color:inherit",
    });
    svg.style.color = "var(--fg, #e8e8e8)";
    const gAll = el("g", { stroke: "currentColor", fill: "none", "stroke-width": "2.5", "stroke-linecap": "round", "stroke-linejoin": "round" });
    svg.appendChild(gAll);
    // wires (path segments + auto-closed return rail)
    for (const w of [...wires, ...returnWires]) {
      gAll.appendChild(el("line", { x1: px(w.x1), y1: py(w.y1), x2: px(w.x2), y2: py(w.y2) }));
    }
    // junction dots: grid points visited by three or more endpoints, or forced
    const dotAt = (gx, gy) => {
      gAll.appendChild(el("circle", { cx: px(gx), cy: py(gy), r: 4.5, fill: "currentColor", stroke: "none" }));
    };
    for (const [k, n] of visits) if (n >= 3) {
      const [gx, gy] = k.split(",").map(Number);
      dotAt(gx, gy);
    }
    for (const k of forcedDots) if (!visits.has(k) || visits.get(k) < 3) {
      const [gx, gy] = k.split(",").map(Number);
      dotAt(gx, gy);
    }
    // symbol drawing in local coords (centered at 0,0, pointing right); the
    // group is rotated so one implementation covers all four directions.
    const SYM = {
      resistor(t) {
        t.appendChild(el("path", { d: "M-28 0 L-23 -9 L-13 9 L-3 -9 L7 9 L17 -9 L28 0" }));
      },
      capacitor(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -8, y2: 0 }));
        t.appendChild(el("line", { x1: -8, y1: -16, x2: -8, y2: 16 }));
        t.appendChild(el("line", { x1: 8, y1: -16, x2: 8, y2: 16 }));
        t.appendChild(el("line", { x1: 8, y1: 0, x2: 28, y2: 0 }));
      },
      cpolar(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -8, y2: 0 }));
        t.appendChild(el("line", { x1: -8, y1: -16, x2: -8, y2: 16 }));
        t.appendChild(el("path", { d: "M8 -16 Q15 0 8 16" }));
        t.appendChild(el("line", { x1: 8, y1: 0, x2: 28, y2: 0 }));
        t.appendChild(el("text", { x: -16, y: -20, "text-anchor": "middle", fill: "currentColor", stroke: "none", "font-size": "14" })).textContent = "+";
      },
      inductor(t) {
        t.appendChild(el("path", { d: "M-28 0 a7 7 0 0 1 14 0 a7 7 0 0 1 14 0 a7 7 0 0 1 14 0 a7 7 0 0 1 14 0" }));
      },
      battery(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -10, y2: 0 }));
        t.appendChild(el("line", { x1: -10, y1: -18, x2: -10, y2: 18 }));
        t.appendChild(el("line", { x1: 10, y1: -9, x2: 10, y2: 9 }));
        t.appendChild(el("line", { x1: 10, y1: 0, x2: 28, y2: 0 }));
        t.appendChild(el("text", { x: -18, y: -24, "text-anchor": "middle", fill: "currentColor", stroke: "none", "font-size": "14" })).textContent = "+";
      },
      diode(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -14, y2: 0 }));
        t.appendChild(el("path", { d: "M-14 -16 L-14 16 L14 0 Z" }));
        t.appendChild(el("line", { x1: 14, y1: -16, x2: 14, y2: 16 }));
        t.appendChild(el("line", { x1: 14, y1: 0, x2: 28, y2: 0 }));
      },
      led(t) {
        SYM.diode(t);
        for (const [ox, oy] of [[4, -20], [-8, -28]]) {
          t.appendChild(el("line", { x1: ox, y1: oy, x2: ox + 16, y2: oy - 12 }));
          t.appendChild(el("path", { d: `M${ox + 16} ${oy - 12} l-8 0 m8 0 l-3 7`, fill: "none" }));
        }
      },
      zener(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -14, y2: 0 }));
        t.appendChild(el("path", { d: "M-14 -16 L-14 16 L14 0 Z" }));
        t.appendChild(el("path", { d: "M14 -16 L8 -20 M14 16 L20 20" }));
        t.appendChild(el("line", { x1: 14, y1: 0, x2: 28, y2: 0 }));
      },
      switch(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -12, y2: 0 }));
        t.appendChild(el("circle", { cx: -12, cy: 0, r: 3, fill: "currentColor", stroke: "none" }));
        t.appendChild(el("circle", { cx: 14, cy: 0, r: 3, fill: "currentColor", stroke: "none" }));
        t.appendChild(el("line", { x1: -12, y1: 0, x2: 14, y2: -20 }));
        t.appendChild(el("line", { x1: 14, y1: 0, x2: 28, y2: 0 }));
      },
      lamp(t) {
        t.appendChild(el("circle", { cx: 0, cy: 0, r: 19 }));
        t.appendChild(el("line", { x1: -13, y1: -13, x2: 13, y2: 13 }));
        t.appendChild(el("line", { x1: -13, y1: 13, x2: 13, y2: -13 }));
      },
      fuse(t) {
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -22, y2: 0 }));
        t.appendChild(el("rect", { x: -22, y: -9, width: 44, height: 18 }));
        t.appendChild(el("line", { x1: -22, y1: 0, x2: 22, y2: 0 }));
        t.appendChild(el("line", { x1: 22, y1: 0, x2: 28, y2: 0 }));
      },
      npn(t) {
        t.appendChild(el("circle", { cx: 0, cy: 0, r: 21 }));
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -9, y2: 0 }));
        t.appendChild(el("line", { x1: -9, y1: -13, x2: -9, y2: 13 }));
        t.appendChild(el("line", { x1: -9, y1: -6, x2: 12, y2: -17 }));
        t.appendChild(el("line", { x1: 12, y1: -17, x2: 12, y2: -28 }));
        t.appendChild(el("line", { x1: -9, y1: 6, x2: 12, y2: 17 }));
        t.appendChild(el("line", { x1: 12, y1: 17, x2: 12, y2: 28 }));
        t.appendChild(el("path", { d: "M12 17 l-9 1 m9 -1 l-4 8" }));
      },
      pnp(t) {
        t.appendChild(el("circle", { cx: 0, cy: 0, r: 21 }));
        t.appendChild(el("line", { x1: -28, y1: 0, x2: -9, y2: 0 }));
        t.appendChild(el("line", { x1: -9, y1: -13, x2: -9, y2: 13 }));
        t.appendChild(el("line", { x1: -9, y1: -6, x2: 12, y2: -17 }));
        t.appendChild(el("line", { x1: 12, y1: -17, x2: 12, y2: -28 }));
        t.appendChild(el("line", { x1: -9, y1: 6, x2: 12, y2: 17 }));
        t.appendChild(el("line", { x1: 12, y1: 17, x2: 12, y2: 28 }));
        t.appendChild(el("path", { d: "M-9 6 l9 1 m-9 -1 l4 8" }));
      },
    };
    const ALIAS = { r: "resistor", c: "capacitor", l: "inductor", v: "battery", vs: "battery", d: "diode", s: "switch", gnd: "ground" };
    for (const s of symbols) {
      const kind = ALIAS[s.t] || s.t;
      if (!SYM[kind]) continue;
      const t = el("g", { transform: `translate(${px(s.mx)},${py(s.my)}) rotate(${s.deg})` });
      SYM[kind](t);
      gAll.appendChild(t);
      if (s.label) {
        const vert = s.deg === 90 || s.deg === 270;
        const lx = vert ? px(s.mx) + 34 : px(s.mx);
        const ly = vert ? py(s.my) + 5 : py(s.my) - 26;
        const txt = el("text", {
          x: lx, y: ly, "text-anchor": vert ? "start" : "middle", fill: "currentColor", stroke: "none",
          "font-size": "15", "font-family": "inherit",
        });
        txt.textContent = s.label;
        gAll.appendChild(txt);
      }
    }
    for (const g of grounds) {
      const t = el("g", { transform: `translate(${px(g.gx)},${py(g.gy) + 6})` });
      t.appendChild(el("line", { x1: 0, y1: 0, x2: 0, y2: 14 }));
      t.appendChild(el("line", { x1: -14, y1: 14, x2: 14, y2: 14 }));
      t.appendChild(el("line", { x1: -9, y1: 20, x2: 9, y2: 20 }));
      t.appendChild(el("line", { x1: -4, y1: 26, x2: 4, y2: 26 }));
      gAll.appendChild(t);
      if (g.label) {
        const txt = el("text", { x: px(g.gx) + 20, y: py(g.gy) + 22, fill: "currentColor", stroke: "none", "font-size": "14" });
        txt.textContent = g.label;
        gAll.appendChild(txt);
      }
    }
    stage.appendChild(svg);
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
      "pre code.language-circuit, pre code.language-schematic, .language-circuit pre code, .language-schematic pre code, " +
      "pre code.language-json, .language-json pre code"
    );
    
    for (const code of blocks) {
      const pre = code.closest("pre");
      if (!pre || pre.dataset.rendered === "1") continue;
      const src = code.textContent;

      const isCirc = code.classList.contains("language-circuit")
        || code.classList.contains("language-schematic")
        || pre.parentElement?.classList.contains("language-circuit")
        || pre.parentElement?.classList.contains("language-schematic");
      if (isCirc) {
        pre.dataset.rendered = "1";
        const wrap = document.createElement("div");
        wrap.className = "diagram-wrap circuit";
        const stage = document.createElement("div");
        stage.className = "diagram-stage";
        wrap.appendChild(stage);
        pre.replaceWith(wrap);
        try {
          const spec = repairCircuit(src);
          renderCircuit(stage, spec);
          attachDiagramViewer(wrap, stage, "Circuit Diagram");
        } catch (e) {
          console.error("circuit render failed:", e);
          renderDiagramError(wrap, "circuit", src);
        }
        continue;
      }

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
