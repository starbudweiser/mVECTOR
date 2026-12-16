import { applyI18n, detectLang, t } from "./i18n.js";

const tauri = window.__TAURI__ || null;
const invoke = (cmd, args = {}) => (tauri ? tauri.core.invoke(cmd, args) : Promise.reject("Tauri indisponible"));

const state = {
  lang: detectLang(),
  theme: localStorage.getItem("mvector_theme") || "sombre",
  meta: null,
  baseW: 600,
  baseH: 450,
  zoom: 1,
  tool: "crop",
  scope: "all",
  crop: null,
  lasso: [],
  promptPoints: [],
  palette: [],
  excludedColors: [],
  history: [],
  historyIdx: -1,
  spacePan: false,
  batchPaths: [],
  batchDir: "",
  lastStats: null,
  redrawPreset: "logo",
  geminiModel: localStorage.getItem("mvector_gemini_model") || "gemini-nano-banana-2.1",
  geminiSize: localStorage.getItem("mvector_gemini_size") || "2K",
  exportOpts: { format: "svg", precision: 2, unit: "px", group_by_color: true, optimize_paths: true },
  options: {
    engine: "deep_curve",
    isolation: "none",
    remove_background: false,
    magic_wand_tolerance: 22.0,
    max_colors: 8,
    curve_tolerance: 0.45,
    corner_sensitivity: 0.75,
    min_speckle_area: 4,
    denoise_strength: 0.2,
    gapless: true,
    layer_mode: "cutout",
  },
};

const $ = (id) => document.getElementById(id);

function showToast(msg, isError = false) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.toggle("err", isError);
  el.classList.add("on");
  el.onclick = () => el.classList.remove("on");
  clearTimeout(showToast._t);
  showToast._t = setTimeout(() => el.classList.remove("on"), isError ? 6000 : 2800);
}

function showProgress(pct, stageKey, filename = "") {
  const ov = $("progressOverlay");
  clearTimeout(showProgress._hide);
  ov.classList.add("on");
  if (filename) $("progressFile").textContent = filename;
  const clamped = Math.max(0, Math.min(100, Math.round(pct)));
  $("progressPct").textContent = `${clamped} %`;
  $("progressFill").style.width = `${clamped}%`;
  $("progressStage").textContent = t(state.lang, stageKey);
}

function hideProgress(delayMs = 180) {
  clearTimeout(showProgress._hide);
  showProgress._hide = setTimeout(() => {
    $("progressOverlay").classList.remove("on");
  }, delayMs);
}

function applyTheme(th) {
  state.theme = th;
  localStorage.setItem("mvector_theme", th);
  const resolved =
    th === "auto"
      ? window.matchMedia("(prefers-color-scheme: light)").matches
        ? "clair"
        : "sombre"
      : th;
  document.documentElement.dataset.th = resolved;
  document.querySelectorAll("#themeSeg button").forEach((b) => b.classList.toggle("on", b.dataset.th === th));
}

function switchView(id) {
  ["viewWelcome", "viewStudio", "viewBatch"].forEach((v) => $(v).classList.toggle("on", v === id));
}

function rgbaHex(c) {
  return "#" + [c[0], c[1], c[2]].map((x) => x.toString(16).padStart(2, "0")).join("");
}

function saveRecent(path, meta) {
  if (!path) return;
  const list = JSON.parse(localStorage.getItem("mvector_recent") || "[]").filter((x) => x.path !== path);
  list.unshift({ path, name: meta.filename, w: meta.width, h: meta.height, fmt: meta.format });
  localStorage.setItem("mvector_recent", JSON.stringify(list.slice(0, 6)));
  renderRecent();
}

function renderRecent() {
  const list = JSON.parse(localStorage.getItem("mvector_recent") || "[]");
  const container = $("recentList");
  if (!list.length) {
    container.innerHTML = `<small style="color:var(--muted)">${t(state.lang, "welcome.empty_recent")}</small>`;
    return;
  }
  const bgs = ["var(--indigo)", "var(--cyan)", "var(--peach)", "var(--purple)"];
  container.innerHTML = list
    .map(
      (item, i) => `
    <div class="recent-item" data-path="${item.path.replace(/"/g, "&quot;")}">
      <div class="thumb" style="background:${bgs[i % bgs.length]}">${item.name.slice(0, 2).toUpperCase()}</div>
      <div class="recent-meta"><b>${item.name}</b><small>${item.w} × ${item.h} · ${item.fmt}</small></div>
    </div>`
    )
    .join("");
  container.querySelectorAll(".recent-item").forEach((el) => {
    el.onclick = () => openImageByPath(el.dataset.path);
  });
}

async function openImageByPath(path) {
  const fname = path.split(/[\\/]/).pop() || "image";
  showProgress(5, "prog.reading", fname);
  try {
    const res = await invoke("load_image_path", { path });
    onImageLoaded(res, path);
  } catch (err) {
    hideProgress(0);
    showToast(String(err));
  }
}

async function openImageByBytes(filename, dataUrl) {
  showProgress(5, "prog.reading", filename);
  try {
    const res = await invoke("load_image_bytes", { filename, dataBase64: dataUrl });
    onImageLoaded(res, null);
  } catch (err) {
    hideProgress(0);
    showToast(String(err));
  }
}

function layoutArtboard() {
  if (!state.meta) return;
  const stage = $("canvasStage");
  const maxW = Math.max(360, stage.clientWidth - 48);
  const maxH = Math.max(260, stage.clientHeight - 48);
  const ratio = Math.min(maxW / state.meta.width, maxH / state.meta.height, 1);
  state.baseW = Math.round(state.meta.width * ratio);
  state.baseH = Math.round(state.meta.height * ratio);
  applyArtboardZoom();
}

function applyArtboardZoom() {
  const ab = $("artboard");
  ab.style.width = `${Math.round(state.baseW * state.zoom)}px`;
  ab.style.height = `${Math.round(state.baseH * state.zoom)}px`;
  $("zoomLabel").textContent = `${Math.round(state.zoom * 100)} %`;
}

function applyAutoAnalysis(analysis) {
  if (!analysis) return;
  $("autoKindBadge").textContent = t(state.lang, analysis.label_key);
  $("autoSummary").textContent = t(state.lang, analysis.summary_key);
  const opt = analysis.recommended_options;
  if (!opt) return;
  state.options = { ...state.options, ...opt };
  $("isolationSelect").value = state.options.isolation;
  $("swRemoveBg").classList.toggle("on", !!state.options.remove_background);
  $("swGapless").classList.toggle("on", !!state.options.gapless);
  $("engineList").querySelectorAll(".eng-item").forEach((x) => x.classList.toggle("on", x.dataset.eng === state.options.engine));
  $("rngColors").value = state.options.max_colors;
  $("valColors").textContent = String(state.options.max_colors);
  $("rngTol").value = state.options.curve_tolerance;
  $("valTol").textContent = `${state.options.curve_tolerance} px`;
  $("rngCorners").value = Math.round(state.options.corner_sensitivity * 100);
  $("valCorners").textContent = `${Math.round(state.options.corner_sensitivity * 100)} %`;
  $("rngSpeckle").value = state.options.min_speckle_area;
  $("valSpeckle").textContent = `${state.options.min_speckle_area} px²`;
}

function onImageLoaded(res, path) {
  state.meta = res.meta;
  state.palette = res.palette;
  state.excludedColors = [];
  state.crop = null;
  state.lasso = [];
  state.promptPoints = [];
  state.history = [];
  state.historyIdx = -1;
  state.zoom = 1;

  if (path) saveRecent(path, res.meta);
  if (res.analysis) applyAutoAnalysis(res.analysis);

  $("studioFilePill").textContent = `${res.meta.filename} · ${res.meta.width} × ${res.meta.height}`;
  $("sourceImg").src = res.preview_data_url;
  $("statusDim").textContent = `${res.meta.width} × ${res.meta.height} px`;

  // Basculer sur le Studio AVANT de mesurer la zone du canevas (sinon clientWidth === 0)
  switchView("viewStudio");
  requestAnimationFrame(() => {
    layoutArtboard();
    renderPalette();
    renderOverlay();
    runVectorize();
  });
}

function renderPalette() {
  const bar = $("paletteBar");
  $("palCount").textContent = String(state.palette.length);
  bar.innerHTML = state.palette
    .map((c, idx) => {
      const hex = rgbaHex(c);
      const ex = state.excludedColors.some((e) => rgbaHex(e) === hex);
      return `<span class="sw-col ${ex ? "excluded" : ""}" data-idx="${idx}" title="${hex}" style="background:${hex}"></span>`;
    })
    .join("");
  bar.querySelectorAll(".sw-col").forEach((el) => {
    el.onclick = () => {
      const c = state.palette[Number(el.dataset.idx)];
      const hex = rgbaHex(c);
      const pos = state.excludedColors.findIndex((e) => rgbaHex(e) === hex);
      if (pos >= 0) state.excludedColors.splice(pos, 1);
      else state.excludedColors.push(c);
      renderPalette();
      runVectorize();
    };
  });
}

function renderOverlay() {
  const svg = $("overlaySvg");
  if (!state.meta) {
    svg.innerHTML = "";
    return;
  }
  const w = state.meta.width;
  const h = state.meta.height;
  svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
  let html = "";
  if (state.crop && state.scope !== "all") {
    const c = state.crop;
    html += `<rect x="${c.x}" y="${c.y}" width="${c.width}" height="${c.height}" fill="none" stroke="var(--acc)" stroke-width="${Math.max(2, w / 280)}" stroke-dasharray="10 6"/>`;
  }
  if (state.lasso.length >= 2) {
    const pts = state.lasso.map((p) => `${p.x},${p.y}`).join(" ");
    html += `<polygon points="${pts}" fill="rgba(157,180,255,0.16)" stroke="var(--acc)" stroke-width="${Math.max(2, w / 300)}"/>`;
  }
  for (const pt of state.promptPoints) {
    const col = pt.positive ? "var(--ok)" : "var(--danger)";
    html += `<circle cx="${pt.x}" cy="${pt.y}" r="${Math.max(6, w / 90)}" fill="${col}" stroke="#fff" stroke-width="${Math.max(2, w / 350)}"/>`;
  }
  svg.innerHTML = html;
}

function snapshotState() {
  return JSON.stringify({
    scope: state.scope,
    crop: state.crop,
    lasso: state.lasso,
    promptPoints: state.promptPoints,
    excludedColors: state.excludedColors,
    options: state.options,
  });
}

function updateUndoButtons() {
  if ($("btnUndo")) $("btnUndo").disabled = state.historyIdx <= 0;
  if ($("btnRedo")) $("btnRedo").disabled = state.historyIdx >= state.history.length - 1;
}

function pushHistory() {
  const snap = snapshotState();
  if (state.history[state.historyIdx] === snap) return;
  state.history = state.history.slice(0, state.historyIdx + 1);
  state.history.push(snap);
  if (state.history.length > 40) state.history.shift();
  state.historyIdx = state.history.length - 1;
  updateUndoButtons();
}

function restoreHistory(idx) {
  if (idx < 0 || idx >= state.history.length) return;
  state.historyIdx = idx;
  const s = JSON.parse(state.history[idx]);
  state.scope = s.scope;
  state.crop = s.crop;
  state.lasso = s.lasso;
  state.promptPoints = s.promptPoints;
  state.excludedColors = s.excludedColors;
  state.options = s.options;

  $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x.dataset.s === state.scope));
  $("isolationSelect").value = state.options.isolation;
  $("swRemoveBg").classList.toggle("on", !!state.options.remove_background);
  $("swGapless").classList.toggle("on", !!state.options.gapless);
  $("engineList").querySelectorAll(".eng-item").forEach((x) => x.classList.toggle("on", x.dataset.eng === state.options.engine));
  $("rngColors").value = state.options.max_colors;
  $("valColors").textContent = String(state.options.max_colors);
  $("rngTol").value = state.options.curve_tolerance;
  $("valTol").textContent = `${state.options.curve_tolerance} px`;
  $("rngCorners").value = Math.round(state.options.corner_sensitivity * 100);
  $("valCorners").textContent = `${Math.round(state.options.corner_sensitivity * 100)} %`;
  $("rngSpeckle").value = state.options.min_speckle_area;
  $("valSpeckle").textContent = `${state.options.min_speckle_area} px²`;

  updateUndoButtons();
  renderPalette();
  renderOverlay();
  runVectorize(false);
}

async function runVectorize(recordHistory = true) {
  if (!state.meta) return;
  if (recordHistory) pushHistory();
  const btn = $("btnVectorize");
  btn.disabled = true;
  btn.textContent = t(state.lang, "insp.running");
  showProgress(10, "prog.crop", state.meta.filename);

  const req = {
    ...state.options,
    crop: state.scope === "crop" ? state.crop : null,
    lasso: state.lasso.length >= 3 ? state.lasso : null,
    prompt_points: state.promptPoints,
    excluded_colors: state.excludedColors,
  };

  try {
    const res = await invoke("vectorize_current", { options: req });
    if (res.model_missing) showToast(t(state.lang, "toast.model_missing"), true);
    $("vectorLayer").innerHTML = res.svg;
    $("wireLayer").innerHTML = res.wireframe_svg;
    state.palette = res.palette.length ? res.palette : state.palette;
    state.lastStats = res.stats;
    renderPalette();
    $("statusStats").textContent = `${res.stats.path_count} chemins · ${res.stats.node_count} nœuds · ${res.stats.color_count} couleurs`;
    $("statusTime").textContent = `● ${res.stats.elapsed_ms} ms · ${res.stats.accelerator}`;
    $("exportSub").textContent = `${res.stats.path_count} chemins · ${res.stats.node_count} nœuds · ${(res.estimated_bytes / 1024).toFixed(1)} Ko`;
    showProgress(100, "prog.done", state.meta.filename);
    hideProgress(220);
  } catch (err) {
    hideProgress(0);
    showToast(String(err));
  } finally {
    btn.disabled = false;
    btn.textContent = t(state.lang, "insp.run");
  }
}

async function pickFiles(multiple = false) {
  if (!tauri) return;
  const selected = await tauri.dialog.open({
    multiple,
    filters: [
      {
        name: "Images",
        extensions: ["png", "jpg", "jpeg", "webp", "tif", "tiff", "bmp", "gif", "ico", "tga", "qoi", "psd", "heic", "heif", "avif", "pdf"],
      },
    ],
  });
  if (!selected) return;
  if (Array.isArray(selected)) {
    if (multiple) {
      for (const p of selected) {
        if (!state.batchPaths.includes(p)) state.batchPaths.push(p);
      }
      renderBatchList();
    } else if (selected[0]) {
      openImageByPath(selected[0]);
    }
  } else {
    openImageByPath(selected);
  }
}

function renderBatchList(results = []) {
  $("homeQueueCount").textContent = String(state.batchPaths.length);
  $("batchCountLabel").textContent = String(state.batchPaths.length);
  const dot = $("studioQueueDot");
  dot.textContent = String(state.batchPaths.length);
  dot.style.display = state.batchPaths.length ? "grid" : "none";

  const box = $("batchItems");
  if (!state.batchPaths.length) {
    box.innerHTML = `<small style="color:var(--muted)">${t(state.lang, "batch.empty")}</small>`;
    return;
  }
  box.innerHTML = state.batchPaths
    .map((p, idx) => {
      const name = p.split(/[\\/]/).pop();
      const res = results.find((r) => r.input_path === p);
      const badge = res
        ? res.ok
          ? `<span class="pill-badge ok">${t(state.lang, "batch.done")} · ${res.elapsed_ms} ms</span>`
          : `<span class="pill-badge warn">Erreur</span>`
        : `<span class="pill-badge">${t(state.lang, "batch.pending")}</span>`;
      return `<div class="batch-row">
        <div class="thumb" style="background:var(--indigo)">${name.slice(0, 2).toUpperCase()}</div>
        <div style="min-width:0"><b style="display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${name}</b><small style="color:var(--muted)">${p}</small></div>
        <div>${badge}</div>
        <button class="btn sm" data-rm="${idx}">×</button>
      </div>`;
    })
    .join("");
  box.querySelectorAll("[data-rm]").forEach((b) => {
    b.onclick = () => {
      state.batchPaths.splice(Number(b.dataset.rm), 1);
      renderBatchList();
    };
  });
}

async function refreshAiStatus() {
  try {
    const st = await invoke("get_ai_status");
    $("accelBadge").textContent = st.accelerator;
    $("settingsAccelBadge").textContent = st.accelerator;
    const installedCount = st.models.filter((m) => m.installed).length;
    $("homeModelsBadge").textContent = `${installedCount} / ${st.models.length}`;
    $("homeModelsList").innerHTML = st.models
      .map(
        (m) => `<div class="ai-row"><span>${m.name}</span><b style="color:${m.installed ? "var(--ok)" : "var(--muted)"}">${
          m.installed ? t(state.lang, "settings.installed") : `${m.size_mb} Mo`
        }</b></div>`
      )
      .join("");

    const colors = ["var(--indigo)", "var(--cyan)", "var(--purple)"];
    $("modelsFolder").textContent = st.shared_dir || st.cache_dir;
    $("modelsFolderHint").textContent = t(state.lang, st.shared_dir_chosen ? "settings.folder_chosen" : st.shared_dir ? "settings.folder_detected" : "settings.folder_default");
    $("btnResetModelsFolder").style.display = st.shared_dir_chosen ? "" : "none";
    $("modelsTable").innerHTML = st.models
      .map(
        (m, i) => `<div class="model-row">
        <span class="model-ico" style="background:${colors[i % colors.length]}">${m.id.slice(0, 2).toUpperCase()}</span>
        <div style="flex:1"><b>${m.name}</b><div style="font-size:calc(11.5px * var(--ts,1));color:var(--muted)">${m.size_mb} Mo${m.location ? ` · ${m.location}` : ""}</div></div>
        ${
          m.installed
            ? m.removable
              ? `<button class="btn sm pill" data-del-model="${m.id}">${t(state.lang, "settings.remove")}</button>`
              : `<span class="pill-badge ok">${t(state.lang, "settings.installed")}</span>`
            : `<button class="btn sm pri pill" data-dl-model="${m.id}">${t(state.lang, "settings.download")}</button>`
        }
      </div>`
      )
      .join("");

    $("modelsTable").querySelectorAll("[data-dl-model]").forEach((btn) => {
      btn.onclick = async () => {
        btn.disabled = true;
        btn.textContent = "…";
        try {
          await invoke("download_ai_model", { modelId: btn.dataset.dlModel });
          await refreshAiStatus();
        } catch (e) {
          showToast(String(e));
          await refreshAiStatus();
        }
      };
    });
    $("modelsTable").querySelectorAll("[data-del-model]").forEach((btn) => {
      btn.onclick = async () => {
        await invoke("remove_ai_model", { modelId: btn.dataset.delModel });
        await refreshAiStatus();
      };
    });
  } catch (_) {}
}

function setupEvents() {
  $("btnPickModelsFolder").onclick = async () => {
    const dir = await tauri.dialog.open({ directory: true });
    if (!dir) return;
    await invoke("set_models_folder", { path: dir });
    await refreshAiStatus();
  };
  $("btnResetModelsFolder").onclick = async () => {
    await invoke("set_models_folder", { path: null });
    await refreshAiStatus();
  };
  // Navigation
  $("brandHome").onclick = () => switchView("viewWelcome");
  $("brandStudio").onclick = () => switchView("viewWelcome");
  $("brandBatch").onclick = () => switchView("viewWelcome");
  $("btnPickFile").onclick = () => pickFiles(false);
  $("btnImportStudio").onclick = () => pickFiles(false);
  $("btnGoBatch").onclick = () => switchView("viewBatch");
  $("btnOpenBatchFromHome").onclick = () => switchView("viewBatch");
  $("btnBatchStudio").onclick = () => switchView("viewBatch");
  $("btnBatchBack").onclick = () => switchView(state.meta ? "viewStudio" : "viewWelcome");
  $("btnClearRecent").onclick = () => {
    localStorage.removeItem("mvector_recent");
    renderRecent();
  };

  // Collage presse-papiers (⌘V / Ctrl+V)
  const handlePaste = async (e) => {
    const items = e.clipboardData?.items || [];
    for (const item of items) {
      if (item.type.startsWith("image/")) {
        const blob = item.getAsFile();
        const reader = new FileReader();
        reader.onload = () => openImageByBytes("clipboard.png", reader.result);
        reader.readAsDataURL(blob);
        return;
      }
    }
  };
  window.addEventListener("paste", handlePaste);
  $("btnPasteHome").onclick = () => showToast("⌘V / Ctrl+V");

  // Glisser-déposer plein-fenêtre (natif Tauri v2 + repli HTML5)
  const setDropActive = (on) => {
    $("dropOverlay").classList.toggle("on", on);
    $("dropZone").classList.toggle("dragover", on);
  };

  const handleDroppedPaths = (paths) => {
    setDropActive(false);
    if (!paths || !paths.length) return;
    if (paths.length === 1 && !$("viewBatch").classList.contains("on")) {
      openImageByPath(paths[0]);
    } else {
      for (const p of paths) {
        if (!state.batchPaths.includes(p)) state.batchPaths.push(p);
      }
      renderBatchList();
      switchView("viewBatch");
    }
  };

  // 1. Événements natifs Tauri v2 (macOS / Windows)
  if (tauri?.webview?.getCurrentWebview) {
    tauri.webview.getCurrentWebview().onDragDropEvent((event) => {
      const tp = event?.payload?.type;
      if (tp === "enter" || tp === "over") {
        setDropActive(true);
      } else if (tp === "leave") {
        setDropActive(false);
      } else if (tp === "drop") {
        handleDroppedPaths(event.payload.paths || []);
      }
    });
  } else if (tauri?.event?.listen) {
    tauri.event.listen("tauri://drag-enter", () => setDropActive(true));
    tauri.event.listen("tauri://drag-over", () => setDropActive(true));
    tauri.event.listen("tauri://drag-leave", () => setDropActive(false));
    tauri.event.listen("tauri://drag-drop", (e) => handleDroppedPaths(e?.payload?.paths || []));
  }

  // 2. Repli HTML5 sur toute la fenêtre
  let dragDepth = 0;
  window.addEventListener("dragenter", (e) => {
    e.preventDefault();
    dragDepth += 1;
    setDropActive(true);
  });
  window.addEventListener("dragover", (e) => {
    e.preventDefault();
    setDropActive(true);
  });
  window.addEventListener("dragleave", (e) => {
    e.preventDefault();
    dragDepth = Math.max(0, dragDepth - 1);
    if (dragDepth === 0) setDropActive(false);
  });
  window.addEventListener("drop", (e) => {
    e.preventDefault();
    dragDepth = 0;
    setDropActive(false);
    const files = Array.from(e.dataTransfer?.files || []);
    if (!files.length) return;
    const file = files[0];
    const reader = new FileReader();
    reader.onload = () => openImageByBytes(file.name, reader.result);
    reader.readAsDataURL(file);
  });

  // 3. Écoute de la progression temps réel émise par Rust
  if (tauri?.event?.listen) {
    tauri.event.listen("process-progress", (e) => {
      const p = e?.payload;
      if (!p) return;
      showProgress(p.pct, p.stage_key, p.filename);
      if (p.pct >= 100) hideProgress(200);
    });
  }

  // Modes de vue Studio
  $("studioViewSeg").querySelectorAll("button").forEach((b) => {
    b.onclick = () => {
      $("studioViewSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
      $("canvasStage").dataset.view = b.dataset.v;
    };
  });

  // Rideau Avant / Après
  let splitDrag = false;
  const moveSplit = (clientX) => {
    const r = $("artboard").getBoundingClientRect();
    const pct = Math.max(5, Math.min(95, ((clientX - r.left) / r.width) * 100));
    $("canvasStage").style.setProperty("--split", `${pct.toFixed(1)}%`);
  };
  $("splitLine").onpointerdown = (e) => { splitDrag = true; $("splitLine").setPointerCapture(e.pointerId); e.stopPropagation(); };
  $("splitLine").onpointermove = (e) => { if (splitDrag) moveSplit(e.clientX); };
  $("splitLine").onpointerup = () => { splitDrag = false; };

  // Zoom vectoriel réel à la roulette de la souris (ancré au pixel exact sous le pointeur, jusqu'à 1600 %)
  const setZoom = (z, anchorX = null, anchorY = null) => {
    const stage = $("canvasStage");
    const ab = $("artboard");
    const oldZoom = state.zoom;
    const newZoom = Math.max(0.15, Math.min(16, z));
    if (Math.abs(newZoom - oldZoom) < 1e-4) return;

    const stageRect = stage.getBoundingClientRect();
    const targetX = anchorX !== null ? anchorX : stageRect.left + stageRect.width / 2;
    const targetY = anchorY !== null ? anchorY : stageRect.top + stageRect.height / 2;

    // Coordonnée normalisée (0..1) du point de l'image situé exactement sous le pointeur
    const before = ab.getBoundingClientRect();
    const normX = before.width > 0 ? (targetX - before.left) / before.width : 0.5;
    const normY = before.height > 0 ? (targetY - before.top) / before.height : 0.5;

    state.zoom = newZoom;
    applyArtboardZoom();

    // Repositionne exactement ce même point de l'image sous (targetX, targetY)
    const after = ab.getBoundingClientRect();
    const newPointX = after.left + normX * after.width;
    const newPointY = after.top + normY * after.height;
    stage.scrollLeft += newPointX - targetX;
    stage.scrollTop += newPointY - targetY;
  };
  $("btnZoomIn").onclick = () => setZoom(state.zoom * 1.25);
  $("btnZoomOut").onclick = () => setZoom(state.zoom / 1.25);
  $("btnZoomFit").onclick = () => {
    state.zoom = 1;
    layoutArtboard();
  };
  $("canvasStage").addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const factor = Math.exp(-e.deltaY * 0.0022);
      setZoom(state.zoom * factor, e.clientX, e.clientY);
    },
    { passive: false }
  );
  // Panoramique par glisser avec Barre Espace + souris, outil Main (H), ou clic molette
  let panDrag = false;
  let panStartX = 0;
  let panStartY = 0;
  let panScrollL = 0;
  let panScrollT = 0;

  window.addEventListener("keydown", (e) => {
    const tag = document.activeElement?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
    if (e.code === "Space" && $("viewStudio").classList.contains("on")) {
      e.preventDefault();
      if (!state.spacePan) {
        state.spacePan = true;
        $("canvasStage").style.cursor = "grab";
      }
    } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z") {
      e.preventDefault();
      if (e.shiftKey) restoreHistory(state.historyIdx + 1);
      else restoreHistory(state.historyIdx - 1);
    } else if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "y") {
      e.preventDefault();
      restoreHistory(state.historyIdx + 1);
    }
  });
  window.addEventListener("keyup", (e) => {
    if (e.code === "Space" && state.spacePan) {
      state.spacePan = false;
      if (!panDrag) $("canvasStage").style.cursor = state.tool === "pan" ? "grab" : "";
    }
  });

  $("btnUndo").onclick = () => restoreHistory(state.historyIdx - 1);
  $("btnRedo").onclick = () => restoreHistory(state.historyIdx + 1);

  $("canvasStage").addEventListener("pointerdown", (e) => {
    if (state.spacePan || state.tool === "pan" || e.button === 1) {
      panDrag = true;
      panStartX = e.clientX;
      panStartY = e.clientY;
      panScrollL = $("canvasStage").scrollLeft;
      panScrollT = $("canvasStage").scrollTop;
      $("canvasStage").style.cursor = "grabbing";
      e.preventDefault();
    }
  });
  window.addEventListener("pointermove", (e) => {
    if (!panDrag) return;
    $("canvasStage").scrollLeft = panScrollL - (e.clientX - panStartX);
    $("canvasStage").scrollTop = panScrollT - (e.clientY - panStartY);
  });
  window.addEventListener("pointerup", () => {
    if (panDrag) {
      panDrag = false;
      $("canvasStage").style.cursor = (state.spacePan || state.tool === "pan") ? "grab" : "";
    }
  });
  window.addEventListener("resize", () => {
    if ($("viewStudio").classList.contains("on")) layoutArtboard();
  });

  // Outils sur le canevas (Main, Recadrage, Lasso, SAM / Baguette, Pipette)
  const selectTool = (tool) => {
    state.tool = tool;
    $("toolRail").querySelectorAll("[data-tool]").forEach((x) => x.classList.toggle("on", x.dataset.tool === tool));
    $("canvasStage").style.cursor = tool === "pan" ? "grab" : "";
    if (tool === "text") {
      state.options.isolation = "text_sauvola";
      $("isolationSelect").value = "text_sauvola";
      runVectorize();
    }
  };
  $("toolRail").querySelectorAll("[data-tool]").forEach((b) => {
    b.onclick = () => selectTool(b.dataset.tool);
  });

  let drawing = false;
  let startPt = null;
  const toImgCoords = (e) => {
    const r = $("artboard").getBoundingClientRect();
    return {
      x: Math.max(0, Math.min(state.meta.width, ((e.clientX - r.left) / r.width) * state.meta.width)),
      y: Math.max(0, Math.min(state.meta.height, ((e.clientY - r.top) / r.height) * state.meta.height)),
    };
  };

  $("artboard").onpointerdown = async (e) => {
    if (!state.meta || splitDrag || state.spacePan || state.tool === "pan" || e.button === 1) return;
    const pt = toImgCoords(e);
    if (state.tool === "crop") {
      drawing = true;
      startPt = pt;
      state.scope = "crop";
      $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x.dataset.s === "crop"));
    } else if (state.tool === "lasso") {
      drawing = true;
      state.lasso = [pt];
    } else if (state.tool === "sam" || state.tool === "wand") {
      const point = { x: pt.x, y: pt.y, positive: e.button !== 2 && !e.altKey };
      // SAM : Maj ajoute une zone, clic droit ou ⌥ en retire ; un clic simple recommence
      const extend = state.tool === "sam" && (e.shiftKey || !point.positive);
      state.promptPoints = extend ? [...state.promptPoints, point] : [point];
      state.options.isolation = state.tool === "sam" ? "sam2" : "magic_wand";
      $("isolationSelect").value = state.options.isolation;
      renderOverlay();
      runVectorize();
    } else if (state.tool === "eyedropper") {
      const c = await invoke("pick_color_at", { x: Math.round(pt.x), y: Math.round(pt.y) });
      showToast(rgbaHex(c));
    }
  };
  $("artboard").oncontextmenu = (e) => {
    if (state.tool === "sam") e.preventDefault();
  };
  $("artboard").onpointermove = (e) => {
    if (!drawing || !state.meta) return;
    const pt = toImgCoords(e);
    if (state.tool === "crop" && startPt) {
      state.crop = {
        x: Math.round(Math.min(startPt.x, pt.x)),
        y: Math.round(Math.min(startPt.y, pt.y)),
        width: Math.max(4, Math.round(Math.abs(pt.x - startPt.x))),
        height: Math.max(4, Math.round(Math.abs(pt.y - startPt.y))),
      };
      renderOverlay();
    } else if (state.tool === "lasso") {
      state.lasso.push(pt);
      renderOverlay();
    }
  };
  $("artboard").onpointerup = async () => {
    if (!drawing) return;
    drawing = false;
    if (state.tool === "crop" && state.crop && (state.crop.width < 12 || state.crop.height < 12)) {
      state.crop = null;
      state.scope = "all";
      $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x.dataset.s === "all"));
      renderOverlay();
    } else if (state.tool === "crop" && state.crop) {
      // Ré-analyse automatiquement la zone recadrée pour adapter moteur, couleurs et détourage
      try {
        const analysis = await invoke("analyze_current", { crop: state.crop });
        applyAutoAnalysis(analysis);
      } catch (_) {}
    }
    runVectorize();
  };

  // Bouton Mode Automatique (ré-analyse la zone ou l'image entière)
  $("btnAutoOptimize").onclick = async () => {
    if (!state.meta) return;
    try {
      const analysis = await invoke("analyze_current", {
        crop: state.scope === "crop" ? state.crop : null,
      });
      applyAutoAnalysis(analysis);
      runVectorize();
    } catch (err) {
      showToast(String(err), true);
    }
  };

  // Redessin IA Haute Définition (Gemini Image) -> suppression fond blanc -> vectorisation auto
  $("redrawPresetSeg").querySelectorAll("button").forEach((b) => {
    b.onclick = () => {
      state.redrawPreset = b.dataset.p;
      $("redrawPresetSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
    };
  });

  $("btnAiRedraw").onclick = async () => {
    if (!state.meta) return;
    const btn = $("btnAiRedraw");
    btn.disabled = true;
    showProgress(10, "prog.ai_redraw", state.meta.filename);
    try {
      const res = await invoke("ai_redraw_current", {
        crop: state.scope === "crop" ? state.crop : null,
        request: {
          api_key: localStorage.getItem("mvector_gemini_key") || "",
          model: state.geminiModel,
          image_size: state.geminiSize,
          preset: state.redrawPreset,
          custom_instruction: $("redrawHint").value || "",
        },
      });
      $("btnRestoreOrig").style.display = "inline-flex";
      // Active automatiquement le retrait du fond blanc pur généré par l'IA
      state.scope = "all";
      $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x.dataset.s === "all"));
      state.options.isolation = "logo_cielab";
      $("isolationSelect").value = "logo_cielab";
      state.options.remove_background = true;
      $("swRemoveBg").classList.add("on");
      onImageLoaded(res, null);
    } catch (err) {
      hideProgress(0);
      showToast(String(err), true);
    } finally {
      btn.disabled = false;
    }
  };

  $("btnRestoreOrig").onclick = async () => {
    try {
      const res = await invoke("restore_original_image");
      $("btnRestoreOrig").style.display = "none";
      state.options.isolation = "none";
      $("isolationSelect").value = "none";
      state.options.remove_background = false;
      $("swRemoveBg").classList.remove("on");
      onImageLoaded(res, null);
    } catch (err) {
      showToast(String(err));
    }
  };

  // Réglages Gemini Image
  $("geminiKeyInput").value = localStorage.getItem("mvector_gemini_key") || "";
  $("geminiKeyInput").onchange = (e) => localStorage.setItem("mvector_gemini_key", e.target.value.trim());
  $("geminiModelSelect").value = state.geminiModel;
  $("geminiModelSelect").onchange = (e) => {
    state.geminiModel = e.target.value;
    localStorage.setItem("mvector_gemini_model", state.geminiModel);
  };
  $("geminiSizeSeg").querySelectorAll("button").forEach((b) => {
    b.classList.toggle("on", b.dataset.sz === state.geminiSize);
    b.onclick = () => {
      state.geminiSize = b.dataset.sz;
      localStorage.setItem("mvector_gemini_size", state.geminiSize);
      $("geminiSizeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
    };
  });

  // Effacer le cadre de recadrage / lasso avec Échap
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && (state.crop || state.lasso.length || state.promptPoints.length)) {
      state.crop = null;
      state.lasso = [];
      state.promptPoints = [];
      state.scope = "all";
      $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x.dataset.s === "all"));
      renderOverlay();
      runVectorize();
    }
  });

  // Inspecteur droit
  $("scopeSeg").querySelectorAll("button").forEach((b) => {
    b.onclick = () => {
      state.scope = b.dataset.s;
      if (state.scope === "all") {
        state.crop = null;
        state.lasso = [];
      }
      $("scopeSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
      renderOverlay();
      runVectorize();
    };
  });
  $("isolationSelect").onchange = (e) => {
    state.options.isolation = e.target.value;
    const isBgMode = ["auto_bg", "bi_ref_net", "rmbg", "logo_cielab"].includes(e.target.value);
    state.options.remove_background = isBgMode;
    $("swRemoveBg").classList.toggle("on", isBgMode);
    runVectorize();
  };
  $("swRemoveBg").onclick = () => {
    $("swRemoveBg").classList.toggle("on");
    state.options.remove_background = $("swRemoveBg").classList.contains("on");
    if (!state.options.remove_background && ["auto_bg", "bi_ref_net", "rmbg"].includes(state.options.isolation)) {
      state.options.isolation = "none";
      $("isolationSelect").value = "none";
    }
    runVectorize();
  };
  $("swGapless").onclick = () => {
    $("swGapless").classList.toggle("on");
    state.options.gapless = $("swGapless").classList.contains("on");
    runVectorize();
  };
  $("engineList").querySelectorAll(".eng-item").forEach((b) => {
    b.onclick = () => {
      $("engineList").querySelectorAll(".eng-item").forEach((x) => x.classList.toggle("on", x === b));
      state.options.engine = b.dataset.eng;
      runVectorize();
    };
  });
  $("rngColors").oninput = (e) => { state.options.max_colors = Number(e.target.value); $("valColors").textContent = e.target.value; };
  $("rngTol").oninput = (e) => { state.options.curve_tolerance = Number(e.target.value); $("valTol").textContent = `${e.target.value} px`; };
  $("rngCorners").oninput = (e) => { state.options.corner_sensitivity = Number(e.target.value) / 100; $("valCorners").textContent = `${e.target.value} %`; };
  $("rngSpeckle").oninput = (e) => { state.options.min_speckle_area = Number(e.target.value); $("valSpeckle").textContent = `${e.target.value} px²`; };
  $("btnVectorize").onclick = () => runVectorize();

  // Export avancé
  $("btnExportStudio").onclick = () => $("modalExport").classList.add("on");
  $("btnCloseExport").onclick = () => $("modalExport").classList.remove("on");
  $("exportFmtGrid").querySelectorAll(".fmt-tile").forEach((b) => {
    b.onclick = () => {
      $("exportFmtGrid").querySelectorAll(".fmt-tile").forEach((x) => x.classList.toggle("on", x === b));
      state.exportOpts.format = b.dataset.fmt;
    };
  });
  $("swExpGroup").onclick = () => {
    $("swExpGroup").classList.toggle("on");
    state.exportOpts.group_by_color = $("swExpGroup").classList.contains("on");
  };
  $("expPrecSeg").querySelectorAll("button").forEach((b) => {
    b.onclick = () => {
      $("expPrecSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
      state.exportOpts.precision = Number(b.dataset.p);
    };
  });
  $("expUnitSeg").querySelectorAll("button").forEach((b) => {
    b.onclick = () => {
      $("expUnitSeg").querySelectorAll("button").forEach((x) => x.classList.toggle("on", x === b));
      state.exportOpts.unit = b.dataset.u;
    };
  });
  $("btnCopySvg").onclick = async () => {
    const svg = await invoke("get_export_svg", { options: state.exportOpts });
    await navigator.clipboard.writeText(svg);
    showToast(t(state.lang, "export.copied"));
  };
  $("btnSaveExport").onclick = async () => {
    if (!tauri) return;
    const ext = state.exportOpts.format;
    const stem = (state.meta?.filename || "vector").replace(/\.[^.]+$/, "");
    const outPath = await tauri.dialog.save({
      defaultPath: `${stem}.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!outPath) return;
    await invoke("export_current", { outputPath: outPath, options: state.exportOpts });
    $("modalExport").classList.remove("on");
    showToast(t(state.lang, "export.saved"));
  };

  // Traitement par lot
  $("btnBatchAdd").onclick = () => pickFiles(true);
  $("btnBatchPickDir").onclick = async () => {
    if (!tauri) return;
    const dir = await tauri.dialog.open({ directory: true });
    if (dir) {
      state.batchDir = dir;
      $("batchDirLabel").textContent = dir;
    }
  };
  $("btnBatchRun").onclick = async () => {
    if (!state.batchPaths.length || !state.batchDir) {
      showToast(t(state.lang, "batch.choose_dir"));
      return;
    }
    const res = await invoke("run_batch", {
      paths: state.batchPaths,
      outputDir: state.batchDir,
      options: { ...state.options, crop: null, lasso: null, prompt_points: [], excluded_colors: [] },
      exportOptions: state.exportOpts,
    });
    renderBatchList(res);
    showToast(`${res.filter((r) => r.ok).length} / ${res.length} ${t(state.lang, "batch.done")}`);
  };

  // Réglages & À propos
  const openSettings = (tab = "general") => {
    $("modalSettings").classList.add("on");
    document.querySelectorAll(".s-tab").forEach((b) => b.classList.toggle("on", b.dataset.stab === tab));
    for (const [id, name] of [["settingsGeneral", "general"], ["settingsModels", "models"], ["settingsRedraw", "redraw"], ["settingsUpdates", "updates"]]) {
      $(id).style.display = tab === name ? "flex" : "none";
    }
    $("settingsTitle").dataset.i18n = `settings.${tab}`;
    $("settingsTitle").textContent = t(state.lang, `settings.${tab}`);
  };
  $("btnOpenSettingsHome").onclick = () => openSettings("general");
  $("btnSettingsStudio").onclick = () => openSettings("general");
  $("btnManageModelsHome").onclick = () => openSettings("models");
  $("btnCloseSettings").onclick = () => $("modalSettings").classList.remove("on");
  document.querySelectorAll(".s-tab").forEach((b) => (b.onclick = () => openSettings(b.dataset.stab)));

  $("themeSeg").querySelectorAll("button").forEach((b) => (b.onclick = () => applyTheme(b.dataset.th)));
  $("langSelect").value = state.lang;
  $("langSelect").onchange = (e) => {
    state.lang = e.target.value;
    localStorage.setItem("mvector_lang", state.lang);
    applyI18n(state.lang);
    renderRecent();
    refreshAiStatus();
  };

  $("btnOpenAboutHome").onclick = () => $("modalAbout").classList.add("on");
  $("btnCloseAbout").onclick = () => $("modalAbout").classList.remove("on");
  $("aboutSupportLink").onclick = () => {
    if (tauri?.opener) tauri.opener.openUrl("https://github.com/sponsors/starbudweiser");
  };

  setupLegibility();
  setupUpdates();
}

// ---------- Lisibilité : police, taille du texte, taille de l'interface ----------
const UI_STEPS = [90, 100, 110, 125, 150];

function setUiSize(pct) {
  localStorage.setItem("mvector_ui_size", pct);
  tauri?.webview?.getCurrentWebview().setZoom(pct / 100);
  $("uiSizeSeg").querySelectorAll("button").forEach((b) => b.classList.toggle("on", Number(b.dataset.v) === pct));
}

function setupLegibility() {
  const readable = (on) => {
    localStorage.setItem("mvector_readable", on ? "1" : "");
    document.documentElement.classList.toggle("readable", on);
    $("swReadable").classList.toggle("on", on);
  };
  const textSize = (pct) => {
    localStorage.setItem("mvector_text_size", pct);
    document.documentElement.style.setProperty("--ts", pct / 100);
    $("textSizeSeg").querySelectorAll("button").forEach((b) => b.classList.toggle("on", Number(b.dataset.v) === pct));
  };
  const uiSize = () => Number(localStorage.getItem("mvector_ui_size")) || 100;

  $("swReadable").onclick = () => readable(!$("swReadable").classList.contains("on"));
  $("textSizeSeg").querySelectorAll("button").forEach((b) => (b.onclick = () => textSize(Number(b.dataset.v))));
  $("uiSizeSeg").querySelectorAll("button").forEach((b) => (b.onclick = () => setUiSize(Number(b.dataset.v))));
  window.addEventListener("keydown", (e) => {
    if (!e.altKey || e.metaKey || e.ctrlKey) return;
    const i = UI_STEPS.findIndex((s) => s >= uiSize());
    let next = null;
    if (e.code === "Equal" || e.code === "NumpadAdd") next = UI_STEPS[Math.min(i + 1, UI_STEPS.length - 1)];
    else if (e.code === "Minus" || e.code === "NumpadSubtract") next = UI_STEPS[Math.max(i - 1, 0)];
    else if (e.code === "Digit0" || e.code === "Numpad0") next = 100;
    if (next === null) return;
    e.preventDefault();
    setUiSize(next);
  });

  readable(localStorage.getItem("mvector_readable") === "1");
  textSize(Number(localStorage.getItem("mvector_text_size")) || 100);
  setUiSize(uiSize());
}

// ---------- Mises à jour ----------
const DAY = 24 * 3600 * 1000;
const autoUpdate = () => localStorage.getItem("mvector_auto_update") !== "0";

async function checkUpdate(manual) {
  try {
    const u = await invoke("check_update");
    localStorage.setItem("mvector_update_checked", Date.now());
    $("btnInstallUpd").style.display = u.available && u.can_install ? "" : "none";
    if (u.available) showToast(`${t(state.lang, "upd.available")} ${u.latest_version}`);
    else if (manual) showToast(t(state.lang, "upd.up_to_date"));
    // Installation seule uniquement quand rien n'est ouvert : jamais pendant un travail
    const idle = !state.meta && !state.batchPaths.length && !$("progressOverlay").classList.contains("on");
    if (!manual && u.available && u.can_install && autoUpdate() && idle) await invoke("install_update");
  } catch (e) {
    if (manual) showToast(String(e), true);
  }
}

function setupUpdates() {
  $("swAutoUpd").classList.toggle("on", autoUpdate());
  $("swAutoUpd").onclick = () => {
    const on = !autoUpdate();
    localStorage.setItem("mvector_auto_update", on ? "1" : "0");
    $("swAutoUpd").classList.toggle("on", on);
  };
  $("btnCheckUpd").onclick = () => checkUpdate(true);
  $("btnInstallUpd").onclick = async () => {
    try {
      await invoke("install_update");
    } catch (e) {
      showToast(String(e), true);
    }
  };
  const due = () => {
    if (autoUpdate() && Date.now() - Number(localStorage.getItem("mvector_update_checked") || 0) > DAY) checkUpdate(false);
  };
  setTimeout(due, 3000);
  setInterval(due, 3600 * 1000);
}

async function init() {
  applyTheme(state.theme);
  applyI18n(state.lang);
  renderRecent();
  renderBatchList();
  setupEvents();
  try {
    const info = await invoke("get_app_info");
    $("aboutVer").textContent = `Version ${info.version}`;
    $("updVersionLabel").textContent = `Version ${info.version}`;
  } catch (_) {}
  await refreshAiStatus();
}

init();
