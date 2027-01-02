(function () {
  "use strict";

  var APP_VERSION = "10.0.2";
  var qs = new URLSearchParams(window.location.search || "");
  var deviceIdParam = qs.get("device_id") || "";
  if (!deviceIdParam) {
    try { deviceIdParam = localStorage.getItem("pm_device_mac") || ""; } catch (_) {}
  }

  if (!Element.prototype.matches) {
    Element.prototype.matches = Element.prototype.msMatchesSelector || Element.prototype.webkitMatchesSelector;
  }
  if (!Element.prototype.closest) {
    Element.prototype.closest = function (s) {
      var el = this;
      do {
        if (el.matches && el.matches(s)) return el;
        el = el.parentElement || el.parentNode;
      } while (el !== null && el.nodeType === 1);
      return null;
    };
  }

  var ICONS = {
    home: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 10v10h14V10"/></svg>',
    live: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="7" width="20" height="14" rx="2"/><polyline points="17 2 12 7 7 2"/></svg>',
    vod: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="20" height="16" rx="2"/><line x1="2" y1="9" x2="22" y2="9"/><line x1="7" y1="4" x2="9" y2="9"/><line x1="15" y1="4" x2="17" y2="9"/></svg>',
    series: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="7" y1="4" x2="7" y2="20"/><line x1="17" y1="4" x2="17" y2="20"/><line x1="3" y1="12" x2="21" y2="12"/></svg>',
    sports: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="12 7 16 10 14.5 15 9.5 15 8 10"/></svg>',
    favorites: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 15.1 8.3 22 9.3 17 14.1 18.2 21 12 17.7 5.8 21 7 14.1 2 9.3 8.9 8.3"/></svg>',
    history: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/></svg>',
    search: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
    settings: '<svg class="ico-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>',
    play: '<svg class="ico-svg" viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>',
    pause: '<svg class="ico-svg" viewBox="0 0 24 24"><rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/></svg>'
  };

  var NAV = [
    { id: "home", ic: "⌂", label: "Início" },
    { id: "live", ic: "📺", label: "TV ao Vivo" },
    { id: "vod", ic: "🎬", label: "Filmes" },
    { id: "series", ic: "🎞", label: "Séries" },
    { id: "sports", ic: "⚽", label: "Esportes" },
    { id: "favorites", ic: "★", label: "Favoritos" },
    { id: "history", ic: "🕘", label: "Histórico" },
    { id: "search", ic: "🔍", label: "Buscar" },
    { id: "settings", ic: "⚙", label: "Configurações" }
  ];
  var TITLES = {
    home: "Início",
    live: "TV ao Vivo",
    vod: "Filmes",
    series: "Séries",
    sports: "Esportes",
    favorites: "Favoritos",
    history: "Histórico",
    search: "Buscar",
    settings: "Configurações"
  };

  var S = {
    screen: "home",
    data: null,
    authenticated: false,
    mac: deviceIdParam || "—",
    prefs: { grouping: "smart", quality: "auto", failover: "on", liveFormat: "hls" },
    selectedCat: { live: "all", vod: "all", series: "all" },
    liveRestored: false,
    activeChannelId: null,
    epgCache: {},
    vodDetailCache: {},
    seriesDetailCache: {},
    favs: {},
    progress: {},
    history: [],
    lastChannel: null,
    searchQuery: "",
    modal: null,
    modalSeason: null,
    catalogLoaded: { live: false, vod: false, series: false, sports: false },
    catalogPromises: {},
    player: {
      open: false,
      meta: null,
      playing: false,
      pos: 0,
      dur: 0,
      speed: 1,
      drawerOpen: false,
      drawerKind: null,
      ended: false,
      audioTracks: [],
      audioIdx: 0,
      subTracks: [],
      subIdx: -1
    },
    hls: null,
    liveRetryTimer: null,
    actPollTimer: null,
    vodLimit: 60,
    seriesLimit: 60
  };

  function $(id) { return document.getElementById(id); }

  function esc(s) {
    return String(s == null ? "" : s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function readJSON(k, fb) {
    try {
      var raw = localStorage.getItem(k);
      return raw ? JSON.parse(raw) : fb;
    } catch (_) { return fb; }
  }

  function writeJSON(k, v) {
    try { localStorage.setItem(k, JSON.stringify(v)); } catch (_) {}
  }

  function fmtTime(sec) {
    sec = Math.max(0, Math.floor(sec || 0));
    var h = Math.floor(sec / 3600);
    var m = Math.floor((sec % 3600) / 60);
    var s = sec % 60;
    var pad = function (n) { return n < 10 ? "0" + n : String(n); };
    return h > 0 ? (h + ":" + pad(m) + ":" + pad(s)) : (pad(m) + ":" + pad(s));
  }

  function parseTs(val) {
    if (typeof val === "number" && isFinite(val)) return val < 1e12 ? val * 1000 : val;
    if (val) {
      var n = Number(val);
      if (isFinite(n) && n > 0) return n < 1e12 ? n * 1000 : n;
      return Date.parse(val) || 0;
    }
    return 0;
  }

  function normalizeProgressSec(t, d) {
    t = Number(t) || 0;
    d = Number(d) || 0;
    if (d > 43200 || (d > 0 && t > d * 10 && t > 1000)) {
      t = Math.floor(t / 1000);
      d = Math.floor(d / 1000);
    }
    if (t > 43200) t = Math.floor(t / 1000);
    if (d > 43200) d = Math.floor(d / 1000);
    if (d > 0 && t > d) t = d;
    return { time: Math.floor(t), duration: Math.floor(d) };
  }

  function normalizeText(str) {
    var s = String(str || "").toLowerCase();
    var map = {
      "á":"a","à":"a","â":"a","ã":"a","ä":"a","å":"a",
      "é":"e","è":"e","ê":"e","ë":"e",
      "í":"i","ì":"i","î":"i","ï":"i",
      "ó":"o","ò":"o","ô":"o","õ":"o","ö":"o",
      "ú":"u","ù":"u","û":"u","ü":"u",
      "ç":"c","ñ":"n"
    };
    var out = "";
    for (var i = 0; i < s.length; i++) {
      var ch = s.charAt(i);
      out += map[ch] || ch;
    }
    return out.toUpperCase();
  }

  function compactText(str) {
    return normalizeText(str).replace(/[^A-Z0-9]/g, "");
  }

  function initials(str) {
    var parts = String(str || "?").trim().split(/\s+/);
    return ((parts[0] || "?").charAt(0) + (parts[1] ? parts[1].charAt(0) : "")).toUpperCase();
  }

  function qualityClass(q) {
    var u = String(q || "").toUpperCase();
    if (u.indexOf("4K") !== -1 || u.indexOf("UHD") !== -1 || u.indexOf("FHD") !== -1) return "gold";
    if (u.indexOf("HD") !== -1) return "info";
    return "";
  }

  function catName(cats, cid) {
    var c = (cats || []).find(function (x) { return String(x.id) === String(cid); });
    return c ? c.name : "";
  }

  function formatExpireDate(raw) {
    if (!raw) return "Ilimitado";
    var s = String(raw).trim();
    if (/^\d{4}-\d{2}-\d{2}/.test(s)) {
      var p = s.slice(0, 10).split("-");
      return p[2] + "/" + p[1] + "/" + p[0];
    }
    if (/^\d+$/.test(s)) {
      var n = Number(s);
      if (n < 1e12) n *= 1000;
      var dt = new Date(n);
      if (!isNaN(dt.getTime())) {
        var dd = dt.getDate();
        var mm = dt.getMonth() + 1;
        return (dd < 10 ? "0" + dd : dd) + "/" + (mm < 10 ? "0" + mm : mm) + "/" + dt.getFullYear();
      }
    }
    return s;
  }

  function detectClientLabel() {
    var ua = navigator.userAgent || "";
    if (/Tizen/i.test(ua)) return "Samsung Tizen Smart TV";
    if (/Web0S|webOS|NetCast/i.test(ua)) return "LG webOS Smart TV";
    if (/VIDAA/i.test(ua)) return "Hisense VIDAA Smart TV";
    if (/Android/i.test(ua)) return "Android / Mobile";
    if (/iPhone|iPad/i.test(ua)) return "Apple iOS";
    return "Smart TV / Browser";
  }

  var toastTimer = null;
  function toast(msg) {
    var el = $("toast");
    if (!el) return;
    el.textContent = msg;
    el.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.classList.remove("show"); }, 2600);
  }

  function tickClock() {
    var d = new Date();
    var h = d.getHours();
    var m = d.getMinutes();
    var el = $("clock");
    if (el) el.textContent = (h < 10 ? "0" + h : h) + ":" + (m < 10 ? "0" + m : m);
  }
  tickClock();
  setInterval(tickClock, 15000);

  /* ==================== PERSISTÊNCIA LOCAL + CLOUD ==================== */
  function loadLocalState() {
    var prefs = readJSON("pm_tvmsx_prefs", null);
    if (prefs) {
      S.prefs.grouping = prefs.grouping || "smart";
      S.prefs.quality = prefs.quality || "auto";
      S.prefs.failover = prefs.failover || "on";
      S.prefs.liveFormat = prefs.liveFormat || "hls";
    }
    S.favs = readJSON("pm_favs", {}) || {};
    var rawProg = readJSON("pm_progress", {}) || {};
    var changed = false;
    Object.keys(rawProg).forEach(function (k) {
      var it = rawProg[k];
      if (!it) return;
      var norm = normalizeProgressSec(it.time, it.duration);
      if (norm.time !== it.time || norm.duration !== it.duration) {
        it.time = norm.time;
        it.duration = norm.duration;
        changed = true;
      }
    });
    if (changed) writeJSON("pm_progress", rawProg);
    S.progress = rawProg;
    S.history = readJSON("pm_hist", []) || [];
    S.lastChannel = readJSON("pm_last_channel", null);
  }

  function savePrefs() {
    writeJSON("pm_tvmsx_prefs", S.prefs);
  }

  function favKey(type, id) { return type + ":" + String(id); }
  function isFav(type, id) { return !!S.favs[favKey(type, id)]; }

  function toggleFav(type, id, title) {
    var k = favKey(type, id);
    var added = false;
    if (S.favs[k]) {
      delete S.favs[k];
      toast("Removido dos favoritos");
    } else {
      S.favs[k] = { type: type, id: String(id), title: title || "" };
      added = true;
      toast("★ Adicionado aos favoritos");
    }
    writeJSON("pm_favs", S.favs);
    if (S.data && S.data.account && S.data.account.username) {
      var st = type === "vod" ? "movie" : type;
      fetch("/api/app/favorites?profile_id=" + encodeURIComponent(S.data.account.username), {
        method: added ? "POST" : "DELETE",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          profile_id: S.data.account.username,
          stream_id: Number(id) || id,
          stream_type: st,
          title: title || ""
        })
      }).catch(function () {});
    }
    return added;
  }

  function progressKey(meta) {
    if (!meta) return "";
    if (meta.type === "episode") return "ep:" + meta.series_id + ":" + meta.season + ":" + meta.episode_num;
    return meta.type + ":" + meta.id;
  }

  function savePlaybackProgress(timeSec, durSec, forceCloud) {
    var m = S.player.meta;
    if (!m || m.type === "live" || !isFinite(timeSec) || timeSec < 1) return;
    var dur = isFinite(durSec) && durSec > 0 ? durSec : 0;
    var completed = dur > 10 && (timeSec / dur >= 0.92 || timeSec >= dur - 2);
    var k = progressKey(m);
    var mediaPoster = m.poster || "";
    var mediaTitle = m.seriesTitle || m.title || "";
    S.progress[k] = {
      time: Math.floor(timeSec),
      duration: Math.floor(dur),
      completed: completed,
      updated: Date.now(),
      title: mediaTitle,
      poster: mediaPoster
    };
    writeJSON("pm_progress", S.progress);

    if (forceCloud && S.data && S.data.account && S.data.account.username) {
      fetch("/api/app/progress?profile_id=" + encodeURIComponent(S.data.account.username), {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          profile_id: S.data.account.username,
          stream_id: m.type === "episode" ? (Number(m.series_id) || m.series_id) : (Number(m.id) || m.id),
          series_id: m.series_id ? (Number(m.series_id) || m.series_id) : 0,
          stream_type: m.type === "episode" ? "series" : "movie",
          title: mediaTitle,
          poster: mediaPoster,
          season_num: m.season ? (Number(m.season) || 1) : 0,
          episode_num: m.episode_num ? (Number(m.episode_num) || 1) : 0,
          current_time: Math.floor(timeSec),
          duration: Math.floor(dur),
          completed: completed,
          device: "Play Max"
        })
      }).catch(function () {});
    }
  }

  function pushHistory(m) {
    var sid = String(m.id);
    S.history = [{ type: m.type, id: sid, title: m.title, poster: m.poster || "", updated: Date.now() }]
      .concat(S.history.filter(function (x) { return !(x.type === m.type && String(x.id) === sid); }))
      .slice(0, 60);
    writeJSON("pm_hist", S.history);

    if (m.type === "live") {
      S.lastChannel = { id: sid, name: m.title, category_id: m.category_id || "all" };
      writeJSON("pm_last_channel", S.lastChannel);
    }

    if (S.data && S.data.account && S.data.account.username) {
      var hasExisting = (m.type === "vod" && S.progress["vod:" + sid] && S.progress["vod:" + sid].time > 5) ||
        (m.type === "series" && Object.keys(S.progress).some(function (k) { return k.indexOf("ep:" + sid + ":") === 0 && S.progress[k] && S.progress[k].time > 5; }));
      if (!hasExisting) {
        fetch("/api/app/progress?profile_id=" + encodeURIComponent(S.data.account.username), {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            profile_id: S.data.account.username,
            stream_id: Number(m.id) || m.id,
            series_id: m.type === "series" ? (Number(m.id) || m.id) : 0,
            stream_type: m.type === "vod" ? "movie" : m.type,
            title: m.title || "",
            poster: m.poster || "",
            current_time: 1,
            duration: 0,
            device: "Play Max"
          })
        }).catch(function () {});
      }
    }
  }

  /* ==================== TELEMETRIA APTABASE ==================== */
  function reportEvent(ev, channelOrTitle, extra) {
    try {
      var mac = S.mac || deviceIdParam || "UNKNOWN";
      var payload = { device_id: mac, event: ev, current_channel: channelOrTitle || "" };
      if (extra) {
        if (extra.media_type) payload.media_type = extra.media_type;
        if (extra.category) payload.category = extra.category;
        if (extra.series_name) payload.series_name = extra.series_name;
        if (extra.episode_name) payload.episode_name = extra.episode_name;
        if (extra.error_code) payload.error_code = String(extra.error_code);
        if (extra.error_message) payload.error_message = extra.error_message;
      }
      fetch("/api/telemetry/device", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload)
      }).catch(function () {});
    } catch (_) {}
  }

  function reportError(errType, errMsg, stack, title, url) {
    try {
      fetch("/api/telemetry/error", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          device_id: S.mac || deviceIdParam || "UNKNOWN",
          error_type: errType,
          error_message: errMsg,
          stack_trace: stack || "",
          channel_or_title: title || "",
          stream_url: url || ""
        })
      }).catch(function () {});
    } catch (_) {}
  }

  /* ==================== BUSCA DE CATÁLOGOS E SYNC ==================== */
  function ensureCatalog(kind, force) {
    if (!S.data || !S.authenticated) return Promise.resolve();
    if (S.catalogLoaded[kind] && !force) return Promise.resolve();
    if (S.catalogPromises[kind] && !force) return S.catalogPromises[kind];
    var url = "/api/app/catalog/" + kind + (S.mac && S.mac !== "—" ? ("?device_id=" + encodeURIComponent(S.mac)) : "");
    var p = fetch(url, { cache: "no-store" })
      .then(function (r) { if (!r.ok) throw new Error("HTTP " + r.status); return r.json(); })
      .then(function (res) {
        if (!S.data) return;
        if (kind === "live") {
          S.data.live_categories = res.live_categories || [];
          S.data.channels = res.channels || [];
        } else if (kind === "vod") {
          S.data.vod_categories = res.vod_categories || [];
          S.data.vods = res.vods || [];
        } else if (kind === "series") {
          S.data.series_categories = res.series_categories || [];
          S.data.series = res.series || [];
        } else if (kind === "sports") {
          S.data.games = res.games || [];
        }
        S.catalogLoaded[kind] = true;
        delete S.catalogPromises[kind];
        if (S.screen === kind || (S.screen === "home" && (kind === "vod" || kind === "series")) || S.screen === "search" || S.screen === "favorites" || S.screen === "history") {
          renderScreen();
        }
      })
      .catch(function () { delete S.catalogPromises[kind]; });
    S.catalogPromises[kind] = p;
    return p;
  }

  function scheduleBackgroundPrefetch() {
    clearTimeout(window._pf1); clearTimeout(window._pf2); clearTimeout(window._pf3); clearTimeout(window._pf4);
    window._pf1 = setTimeout(function () { ensureCatalog("live"); }, 250);
    window._pf2 = setTimeout(function () { ensureCatalog("vod"); }, 1000);
    window._pf3 = setTimeout(function () { ensureCatalog("series"); }, 2000);
    window._pf4 = setTimeout(function () { ensureCatalog("sports"); }, 3000);
  }

  function syncCloudUserData() {
    if (!S.data || !S.data.account || !S.data.account.username) return;
    var u = encodeURIComponent(S.data.account.username);
    fetch("/api/app/favorites?profile_id=" + u, { cache: "no-store" })
      .then(function (r) { return r.json(); })
      .then(function (fd) {
        var box = fd && fd.data ? fd.data : fd;
        if (box && !Array.isArray(box)) {
          (box.movie || []).forEach(function (id) { S.favs["vod:" + String(id)] = { type: "vod", id: String(id) }; });
          (box.series || []).forEach(function (id) { S.favs["series:" + String(id)] = { type: "series", id: String(id) }; });
          (box.live || []).forEach(function (id) { S.favs["live:" + String(id)] = { type: "live", id: String(id) }; });
          writeJSON("pm_favs", S.favs);
        } else if (fd && Array.isArray(fd.items)) {
          fd.items.forEach(function (it) {
            var k = (it.item_type || "vod") + ":" + String(it.item_id);
            S.favs[k] = { type: it.item_type || "vod", id: String(it.item_id), title: it.title || "" };
          });
          writeJSON("pm_favs", S.favs);
        }
        if (S.screen === "favorites" || S.screen === "live") renderScreen();
      }).catch(function () {});

    fetch("/api/app/progress?profile_id=" + u, { cache: "no-store" })
      .then(function (r) { return r.json(); })
      .then(function (pd) {
        var arr = (pd && Array.isArray(pd.data)) ? pd.data : ((pd && Array.isArray(pd.items)) ? pd.items : []);
        arr.sort(function (a, b) { return parseTs(b.updated_at) - parseTs(a.updated_at); });
        var serverHist = [];
        arr.forEach(function (it) {
          var sid = it.series_id && Number(it.series_id) > 0 ? String(it.series_id) : String(it.stream_id || it.item_id || "");
          if (!sid || sid === "0") return;
          var st = String(it.stream_type || it.item_type || "movie").toLowerCase();
          var tp = st === "live" ? "live" : ((Number(it.series_id || 0) > 0 || st.indexOf("seri") !== -1 || Number(it.season_num || 0) > 0) ? "series" : "vod");
          var upd = parseTs(it.updated_at) || Date.now();
          if (!serverHist.some(function (h) { return h.type === tp && String(h.id) === sid; })) {
            serverHist.push({ type: tp, id: sid, title: it.title || "", poster: it.poster || "", updated: upd });
          }
          var norm = normalizeProgressSec(it.current_time || 0, it.duration || 0);
          var comp = !!it.completed || (norm.duration > 10 && norm.time / norm.duration >= 0.92);
          if (tp === "vod" && norm.time >= 5) {
            var vk = "vod:" + sid;
            if (!S.progress[vk] || (S.progress[vk].updated || 0) <= upd) {
              S.progress[vk] = {
                time: norm.time, duration: norm.duration, completed: comp, updated: upd,
                title: it.title || (S.progress[vk] && S.progress[vk].title) || "",
                poster: it.poster || (S.progress[vk] && S.progress[vk].poster) || ""
              };
            }
          } else if (tp === "series" && norm.time >= 5 && Number(it.season_num || 0) > 0 && Number(it.episode_num || 0) > 0) {
            var ek = "ep:" + sid + ":" + String(it.season_num) + ":" + String(it.episode_num);
            if (!S.progress[ek] || (S.progress[ek].updated || 0) <= upd) {
              S.progress[ek] = {
                time: norm.time, duration: norm.duration, completed: comp, updated: upd,
                title: it.title || (S.progress[ek] && S.progress[ek].title) || "",
                poster: it.poster || (S.progress[ek] && S.progress[ek].poster) || ""
              };
            }
          }
        });
        var mergedHist = serverHist.slice();
        (S.history || []).forEach(function (lh) {
          if (!mergedHist.some(function (sh) { return sh.type === lh.type && String(sh.id) === String(lh.id); })) {
            mergedHist.push(lh);
          }
        });
        mergedHist.sort(function (a, b) { return (b.updated || 0) - (a.updated || 0); });
        S.history = mergedHist.slice(0, 60);
        writeJSON("pm_progress", S.progress);
        writeJSON("pm_hist", S.history);
        if (S.screen === "home" || S.screen === "history") renderScreen();
      }).catch(function () {});
  }

  function bootstrap(forceRefresh) {
    var qp = [];
    if (deviceIdParam) qp.push("device_id=" + encodeURIComponent(deviceIdParam));
    if (forceRefresh) qp.push("refresh=1");
    var q = qp.length ? ("?" + qp.join("&")) : "";
    if (forceRefresh) toast("⏳ Sincronizando com o Painel Unificado…");

    fetch("/api/app/bootstrap" + q, { cache: "no-store" })
      .then(function (r) { if (!r.ok) throw new Error("HTTP " + r.status); return r.json(); })
      .then(function (d) {
        S.data = d;
        S.authenticated = !!d.authenticated;
        if (d.mac) {
          S.mac = d.mac;
          deviceIdParam = d.mac;
          try { localStorage.setItem("pm_device_mac", d.mac); } catch (_) {}
          try { document.cookie = "pm_mac=" + encodeURIComponent(d.mac) + "; path=/; max-age=315360000; SameSite=Lax"; } catch (_) {}
        }
        $("sideMac").textContent = S.mac;
        $("sideVer").textContent = "v" + (d.version || APP_VERSION);
        if (d.account && d.account.username) {
          $("topMeta").textContent = d.account.username + " · MAC " + S.mac;
        }
        if (!d.partial) {
          S.catalogLoaded = { live: true, vod: true, series: true, sports: true };
        } else {
          S.catalogLoaded = { live: false, vod: false, series: false, sports: !!(d.games && d.games.length) };
        }

        if (!S.authenticated) {
          renderActivation(d);
          return;
        }
        hideActivation();
        syncCloudUserData();
        renderNav();
        renderScreen();
        focusFirst();
        if (d.partial) scheduleBackgroundPrefetch();
        if (forceRefresh) toast("✅ Catálogo atualizado!");
      })
      .catch(function () {
        toast("⚠️ Falha ao conectar ao servidor.");
      });
  }

  /* ==================== ATIVAÇÃO / PRIMEIRO ACESSO ==================== */
  function renderActivation(d) {
    var box = $("activation");
    if (!box) return;
    var acc = (d && d.account) || {};
    var statusText = acc.status || "Dispositivo aguardando liberação no Painel Unificado";
    box.innerHTML =
      '<div class="act-card">' +
        '<img class="act-logo" src="/assets/logo.png" alt="Play Max" onerror="this.style.display=\'none\'" />' +
        '<h1>Ativar este aparelho</h1>' +
        '<p>Informe o endereço <b>MAC</b> abaixo ao seu revendedor ou libere-o no <b>Painel Unificado</b> para liberar os canais, filmes e séries.</p>' +
        '<div class="mac-label">MAC DO APARELHO</div>' +
        '<div class="mac-big">' + esc(S.mac) + '</div>' +
        '<div class="act-status">' + esc(statusText) + '</div>' +
        '<div><button class="act-btn focusable" id="btnCheckActivation" data-key="act-check">Verificar liberação agora</button></div>' +
        '<div class="act-check-info" id="actCheckInfo">Verificando automaticamente a cada 10s…</div>' +
        '<div class="act-note">Play Max • Smart TV v' + esc(APP_VERSION) + '</div>' +
      '</div>';
    box.style.display = "flex";
    var btn = $("btnCheckActivation");
    if (btn) btn.onclick = function () { bootstrap(true); };
    clearInterval(S.actPollTimer);
    S.actPollTimer = setInterval(function () {
      if (!S.authenticated) bootstrap(true);
      else clearInterval(S.actPollTimer);
    }, 10000);
  }

  function hideActivation() {
    clearInterval(S.actPollTimer);
    var box = $("activation");
    if (box) box.style.display = "none";
  }

  /* ==================== HELPERS DE CATÁLOGO ==================== */
  function findChannel(id) {
    return ((S.data && S.data.channels) || []).find(function (c) {
      return String(c.id) === String(id) || (c.variants || []).some(function (v) { return String(v.id) === String(id); });
    }) || null;
  }
  function findVod(id) {
    return ((S.data && S.data.vods) || []).find(function (v) { return String(v.id) === String(id); }) || null;
  }
  function findSeries(id) {
    return ((S.data && S.data.series) || []).find(function (s) { return String(s.id) === String(id); }) || null;
  }
  function seriesLatestEpisodeProgress(sid) {
    var best = null;
    var prefix = "ep:" + String(sid) + ":";
    Object.keys(S.progress).forEach(function (k) {
      if (k.indexOf(prefix) !== 0) return;
      var e = S.progress[k];
      if (!e || !(Number(e.time) >= 1)) return;
      if (!best || (e.updated || 0) > (best.updated || 0)) {
        var parts = k.split(":");
        best = { key: k, season: parts[2], episode_num: parts[3], entry: e, updated: e.updated || 0 };
      }
    });
    return best;
  }

  function progressEntries() {
    var list = [];
    var seenSeries = {};
    Object.keys(S.progress).forEach(function (k) {
      var e = S.progress[k];
      if (!e || !(Number(e.time) >= 5)) return;
      if (k.indexOf("vod:") === 0) {
        var vid = k.slice(4);
        var v = findVod(vid);
        if (v) {
          list.push({ type: "vod", id: vid, title: v.title, img: v.poster || "", quality: v.quality || "HD", time: e.time, duration: e.duration || 0, completed: !!e.completed, updated: e.updated || 0, vod: v });
        } else if (e.title) {
          list.push({ type: "vod", id: vid, title: e.title, img: e.poster || "", quality: "HD", time: e.time, duration: e.duration || 0, completed: !!e.completed, updated: e.updated || 0 });
        }
      } else if (k.indexOf("ep:") === 0) {
        var parts = k.split(":");
        if (parts.length >= 4) {
          var sid = parts[1], sn = parts[2], en = parts[3];
          var prev = seenSeries[sid];
          if (!prev || (e.updated || 0) > prev.updated) {
            var s = findSeries(sid);
            var realTitle = (s && s.title) || (e.title && e.title.indexOf("Série #") !== 0 ? e.title : "");
            if (!realTitle) return;
            seenSeries[sid] = {
              type: "series", id: sid,
              title: realTitle,
              img: (s && (s.cover || s.poster)) || e.poster || "",
              quality: (s && s.quality) || "HD",
              sub: "T" + sn + " E" + en + " · " + fmtTime(e.time),
              time: e.time, duration: e.duration || 0, completed: !!e.completed, updated: e.updated || 0,
              series: s
            };
          }
        }
      }
    });
    Object.keys(seenSeries).forEach(function (sid) { list.push(seenSeries[sid]); });
    list.sort(function (a, b) { return (b.updated || 0) - (a.updated || 0); });
    return list;
  }

  function cardHtml(item, opts) {
    opts = opts || {};
    var icon = opts.icon || initials(item.title);
    var prog = item.progress && item.progress.duration ? Math.min(100, Math.round((item.progress.time / item.progress.duration) * 100)) : (item.progress && item.progress.time > 10 ? 15 : 0);
    var imgTag = item.img ? '<img class="thumb-img" loading="lazy" src="' + esc(item.img) + '" alt="" onerror="this.style.display=\'none\'" />' : "";
    return '<button class="card ' + (opts.cls || "poster") + ' focusable" ' + opts.attrs + ' data-key="' + esc(opts.key || "") + '">' +
      '<div class="thumb">' + imgTag + '<span class="init">' + esc(icon) + '</span>' +
        '<span class="pill ' + qualityClass(item.quality) + '">' + esc(item.quality || "HD") + '</span></div>' +
      '<div class="body"><div class="title">' + esc(item.title) + '</div><div class="meta">' + esc(opts.meta || "") + '</div>' +
      (prog ? '<div class="progress-track"><div class="progress-fill" style="width:' + prog + '%"></div></div>' : "") +
      '</div></button>';
  }

  /* ==================== NAVEGAÇÃO & RENDER ==================== */
  function renderNav() {
    var html = "";
    NAV.forEach(function (n) {
      html += '<button class="nav-item focusable ' + (S.screen === n.id ? "active" : "") + '" data-nav="' + n.id + '" data-key="nav-' + n.id + '">' +
        (ICONS[n.id] || '') + '<span>' + n.label + '</span></button>';
    });
    $("nav").innerHTML = html;
  }

  function setScreen(id) {
    if (id !== "home") pushNavGuard();
    S.screen = id;
    if (id === "live" && !S.liveRestored && S.lastChannel && S.lastChannel.category_id) {
      S.liveRestored = true;
      S.selectedCat.live = S.lastChannel.category_id;
    }
    if (id === "live" && !S.catalogLoaded.live) ensureCatalog("live");
    if (id === "vod" && !S.catalogLoaded.vod) ensureCatalog("vod");
    if (id === "series" && !S.catalogLoaded.series) ensureCatalog("series");
    if (id === "sports" && !S.catalogLoaded.sports) ensureCatalog("sports");
    if ((id === "favorites" || id === "history" || id === "search")) {
      ensureCatalog("live");
      ensureCatalog("vod");
      ensureCatalog("series");
    }
    renderNav();
    renderScreen();
    focusFirst();
  }

  function renderScreen() {
    var root = $("appRoot");
    if (root) root.classList.toggle("compact", S.screen !== "home");
    $("topTitle").textContent = TITLES[S.screen] || "Início";
    var view = $("view");
    view.className = "view";

    if (S.screen === "home") renderHome();
    else if (S.screen === "live") renderLive();
    else if (S.screen === "vod") renderVod();
    else if (S.screen === "series") renderSeries();
    else if (S.screen === "sports") renderSports();
    else if (S.screen === "favorites") renderFavorites();
    else if (S.screen === "history") renderHistory();
    else if (S.screen === "search") renderSearch();
    else if (S.screen === "settings") renderSettings();
  }

  function renderHome() {
    var d = S.data || {};
    var acc = d.account || {};
    var vods = (d.vods || []).slice(0, 14);
    var sers = (d.series || []).slice(0, 14);
    var cont = progressEntries().filter(function (e) { return !e.completed; }).slice(0, 14);

    var html =
      '<div class="welcome">' +
        '<div class="welcome-text">' +
          '<div class="welcome-kicker">Bem-vindo ao Play Max</div>' +
          '<h1>Olá, ' + esc(acc.username || "Assinante") + '</h1>' +
          '<p class="welcome-plan">Plano <b>' + esc(acc.status || "Ativo") + '</b> · válido até <b>' + esc(formatExpireDate(acc.expires_at)) + '</b></p>' +
          '<p class="welcome-hint">Use as setas do controle para navegar e OK para abrir.</p>' +
        '</div>' +
        '<img class="welcome-logo" src="/assets/logo.png" alt="Play Max" onerror="this.style.display=\'none\'" />' +
      '</div>';

    if (cont.length) {
      html += '<div class="sec-head"><h2>Continuar assistindo</h2><span>' + cont.length + ' em andamento</span></div><div class="row home-row">';
      cont.forEach(function (e, i) {
        var attrs = e.type === "vod"
          ? 'data-open-vod="' + esc(e.id) + '"'
          : 'data-open-series="' + esc(e.id) + '"';
        var meta = e.type === "vod" ? ("Parou em " + fmtTime(e.time)) : e.sub;
        html += cardHtml({ title: e.title, quality: e.quality, img: e.img, progress: { time: e.time, duration: e.duration } }, { cls: "poster", attrs: attrs, key: "hc-" + i, meta: meta });
      });
      html += '</div>';
    }

    html += '<div class="sec-head"><h2>Filmes recentes</h2><span>' + vods.length + ' títulos</span></div><div class="row home-row">' +
      (vods.map(function (v, i) {
        return cardHtml({ title: v.title, quality: v.quality, img: v.poster || "" }, { cls: "poster", attrs: 'data-open-vod="' + esc(v.id) + '"', key: "hv-" + i, meta: catName(d.vod_categories, v.category_id) || "Filme" });
      }).join("") || '<div class="empty">Carregando filmes…</div>') +
      '</div>';

    html += '<div class="sec-head"><h2>Séries recentes</h2><span>' + sers.length + ' títulos</span></div><div class="row home-row">' +
      (sers.map(function (s, i) {
        return cardHtml({ title: s.title, quality: s.quality, img: s.cover || s.poster || "" }, { cls: "poster", attrs: 'data-open-series="' + esc(s.id) + '"', key: "hs-" + i, meta: catName(d.series_categories, s.category_id) || "Série" });
      }).join("") || '<div class="empty">Carregando séries…</div>') +
      '</div>';

    $("view").innerHTML = html;
  }

  /* ==================== TV AO VIVO (3 COLUNAS + EPG) ==================== */
  function getFilteredLiveChannels() {
    var d = S.data || {};
    var chs = d.channels || [];
    var cat = S.selectedCat.live || "all";
    var list = chs;
    if (cat === "favorites") {
      list = chs.filter(function (c) {
        return isFav("live", c.id) || (c.variants || []).some(function (v) { return isFav("live", v.id); });
      });
    } else if (cat === "watched") {
      var histIds = {};
      S.history.forEach(function (h) { if (h.type === "live") histIds[String(h.id)] = true; });
      list = chs.filter(function (c) {
        return histIds[String(c.id)] || (c.variants || []).some(function (v) { return histIds[String(v.id)]; });
      });
    } else if (cat === "jogos") {
      var names = [];
      (d.games || []).forEach(function (g) {
        (g.canais || []).forEach(function (bc) { if (bc.nome) names.push(normalizeText(bc.nome)); });
      });
      list = chs.filter(function (c) {
        var cn = normalizeText(c.name);
        return names.some(function (n) { return cn.indexOf(n) !== -1 || n.indexOf(cn) !== -1; });
      });
    } else if (cat !== "all") {
      list = chs.filter(function (c) { return String(c.category_id) === String(cat); });
    }
    if (S.lastChannel) {
      var lastId = String(S.lastChannel.id);
      list = list.slice().sort(function (a, b) {
        var aLast = String(a.id) === lastId || (a.variants || []).some(function (v) { return String(v.id) === lastId; });
        var bLast = String(b.id) === lastId || (b.variants || []).some(function (v) { return String(v.id) === lastId; });
        return (bLast ? 1 : 0) - (aLast ? 1 : 0);
      });
    }
    return list;
  }

  function renderLive() {
    var d = S.data || {};
    var view = $("view");
    view.className = "view catalog-view";

    if (!S.catalogLoaded.live && !(d.channels && d.channels.length)) {
      view.innerHTML = '<div class="empty">⏳ Carregando lista de canais…</div>';
      return;
    }

    var smartCats = S.prefs.grouping === "smart"
      ? [{ id: "all", name: "Todos" }, { id: "jogos", name: "⚽ Jogos do Dia" }, { id: "watched", name: "🕘 Assistidos" }, { id: "favorites", name: "★ Favoritos" }]
      : [{ id: "all", name: "Todos" }];
    var cats = smartCats.concat(d.live_categories || []);
    var list = getFilteredLiveChannels();

    if (!S.activeChannelId || !list.some(function (c) { return String(c.id) === String(S.activeChannelId); })) {
      S.activeChannelId = list[0] ? list[0].id : null;
    }
    var activeCh = list.find(function (c) { return String(c.id) === String(S.activeChannelId); }) || list[0] || null;

    var catHtml = cats.map(function (c) {
      return '<button class="cat-btn focusable ' + (String(S.selectedCat.live) === String(c.id) ? "active" : "") + ' ' + (c.id === "favorites" ? "fav" : "") + '" data-live-cat="' + esc(c.id) + '" data-key="lcat-' + esc(c.id) + '"><span>' + esc(c.name) + '</span></button>';
    }).join("");

    var chHtml = list.slice(0, 180).map(function (c, i) {
      var isLast = S.lastChannel && (String(c.id) === String(S.lastChannel.id) || (c.variants || []).some(function (v) { return String(v.id) === String(S.lastChannel.id); }));
      var isSel = activeCh && String(activeCh.id) === String(c.id);
      var seenQ = {};
      var uniqQ = [];
      var rawQ = (c.variants && c.variants.length) ? c.variants.map(function (v) { return v.quality || "HD"; }) : [c.quality || "HD"];
      rawQ.forEach(function (ql) {
        var normQ = String(ql || "HD").toUpperCase();
        if (!seenQ[normQ]) { seenQ[normQ] = true; uniqQ.push(normQ); }
      });
      var qTags = uniqQ.map(function (ql) { return '<span class="pill ' + qualityClass(ql) + '">' + esc(ql) + '</span>'; }).join("");
      var logoImg = c.logo ? '<img loading="lazy" src="' + esc(c.logo) + '" alt="" onerror="this.style.display=\'none\'" />' : "";
      return '<button class="ch-item focusable ' + (isLast ? "last" : "") + ' ' + (isSel ? "active" : "") + '" data-select-channel="' + esc(c.id) + '" data-play-channel="' + esc(c.id) + '" data-key="lch-' + i + '">' +
        '<span class="logo">' + logoImg + esc(initials(c.name)) + '</span>' +
        '<span class="ch-main"><span class="nm">' + esc(c.name) + '</span><span class="epgline">' + esc(catName(d.live_categories, c.category_id) || "TV ao Vivo") + '</span></span>' +
        '<span class="tags">' + (isLast ? '<span class="pill gold">ÚLTIMO</span>' : "") + qTags + '</span></button>';
    }).join("") || '<div class="empty">Nenhum canal nesta categoria.</div>';

    view.innerHTML =
      '<div class="split3">' +
        '<div class="panel"><div class="list-head">CATEGORIAS</div>' + catHtml + '</div>' +
        '<div class="panel ch-panel"><div class="list-head">' + list.length + ' CANAIS</div><div class="ch-list">' + chHtml + '</div></div>' +
        '<div class="detail-pane" id="liveDetailPane"></div>' +
      '</div>';

    renderLiveDetailPane(activeCh);
  }

  function renderLiveDetailPane(ch) {
    var pane = $("liveDetailPane");
    if (!pane) return;
    if (!ch) {
      pane.innerHTML = '<div class="empty">Selecione um canal para ver detalhes e programação.</div>';
      return;
    }
    var fav = isFav("live", ch.id);
    var catNm = catName((S.data && S.data.live_categories) || [], ch.category_id) || "TV ao Vivo";
    var logoImg = ch.logo ? '<img src="' + esc(ch.logo) + '" alt="" onerror="this.style.display=\'none\'" />' : "";
    pane.innerHTML =
      '<div class="detail-head">' +
        '<div class="logo-big">' + logoImg + esc(initials(ch.name)) + '</div>' +
        '<div><div class="big">' + esc(ch.name) + '</div><div class="muted">' + esc(catNm) + ' · ' + esc(ch.quality || "HD") + '</div></div>' +
      '</div>' +
      '<div class="btn-row">' +
        '<button class="btn primary focusable" data-play-channel="' + esc(ch.id) + '" data-key="live-play">▶ Assistir agora</button>' +
        '<button class="btn focusable" data-fav-toggle="live:' + esc(ch.id) + '" data-fav-title="' + esc(ch.name) + '" data-key="live-fav">' + (fav ? "★ Remover favorito" : "☆ Favoritar") + '</button>' +
      '</div>' +
      '<div class="detail-section">Programação (EPG)</div>' +
      '<div class="epg-list" id="liveEpgList"><div class="muted">Carregando programação…</div></div>';

    var epgBox = $("liveEpgList");
    var cid = String(ch.id);
    if (S.epgCache[cid]) {
      paintEpgList(epgBox, S.epgCache[cid]);
    } else {
      fetch("/api/app/epg?device_id=" + encodeURIComponent(S.mac) + "&id=" + encodeURIComponent(cid))
        .then(function (r) { return r.json(); })
        .then(function (res) {
          var items = (res && res.items) || [];
          S.epgCache[cid] = items;
          if ($("liveEpgList") === epgBox) paintEpgList(epgBox, items);
        })
        .catch(function () {
          if ($("liveEpgList") === epgBox) epgBox.innerHTML = '<div class="muted">Programação indisponível no momento.</div>';
        });
    }
  }

  function paintEpgList(el, items) {
    if (!el) return;
    if (!items || !items.length) {
      el.innerHTML = '<div class="muted">Sem grade EPG disponível para este canal.</div>';
      return;
    }
    el.innerHTML = items.slice(0, 6).map(function (p, i) {
      return '<div class="epg-item ' + (i === 0 ? "now" : "") + '"><b>' + (i === 0 ? "• AGORA · " : "") + esc(p.title || "Programação") + '</b><span>' + esc(p.start || "") + (p.stop ? " - " + esc(p.stop) : "") + '</span></div>';
    }).join("");
  }

  /* ==================== FILMES & SÉRIES ==================== */
  function renderVod() {
    var d = S.data || {};
    var view = $("view");
    view.className = "view catalog-view";
    var cats = [{ id: "all", name: "Todos" }, { id: "history", name: "▶ Continuar assistindo" }, { id: "favorites", name: "★ Favoritos" }].concat(d.vod_categories || []);
    var list = (d.vods || []).filter(function (v) {
      var cat = S.selectedCat.vod;
      if (cat === "favorites") return isFav("vod", v.id);
      if (cat === "history") { var pr = S.progress["vod:" + v.id]; return !!(pr && Number(pr.time) >= 5); }
      return cat === "all" || String(v.category_id) === String(cat);
    });
    if (S.selectedCat.vod === "history") {
      list.sort(function (a, b) { return ((S.progress["vod:" + b.id] || {}).updated || 0) - ((S.progress["vod:" + a.id] || {}).updated || 0); });
    }

    var shown = list.slice(0, S.vodLimit);
    var catHtml = cats.map(function (c) {
      return '<button class="cat-btn focusable ' + (String(S.selectedCat.vod) === String(c.id) ? "active" : "") + ' ' + (c.id === "favorites" ? "fav" : "") + '" data-vod-cat="' + esc(c.id) + '" data-key="vcat-' + esc(c.id) + '"><span>' + esc(c.name) + '</span></button>';
    }).join("");

    var gridHtml = shown.map(function (v, i) {
      var vp = S.progress["vod:" + v.id];
      return cardHtml({ title: v.title, quality: v.quality, img: v.poster || "", progress: vp && !vp.completed ? vp : null }, {
        cls: "poster",
        attrs: 'data-open-vod="' + esc(v.id) + '"',
        key: "vod-" + i,
        meta: catName(d.vod_categories, v.category_id) || "Filme"
      });
    }).join("") || '<div class="empty">Nenhum filme encontrado nesta categoria.</div>';

    var moreBtn = list.length > shown.length
      ? '<div style="margin-top:8px"><button class="btn focusable" data-click="more-vod" data-key="more-vod">Carregar mais (' + (list.length - shown.length) + ' restantes)</button></div>'
      : "";

    view.innerHTML =
      '<div class="split">' +
        '<div class="panel"><div class="list-head">CATEGORIAS</div>' + catHtml + '</div>' +
        '<div class="catalog-main"><div class="catalog-head"><h1>Filmes</h1><span class="pill">' + list.length + ' títulos</span></div>' +
          '<div class="grid">' + gridHtml + '</div>' + moreBtn +
        '</div>' +
        '<div class="detail-pane"><div class="detail-kicker">Dica</div><div class="big">Selecione um filme</div><div class="muted">Pressione OK para ver a sinopse completa, duração, nota e iniciar a reprodução.</div></div>' +
      '</div>';
  }

  function renderSeries() {
    var d = S.data || {};
    var view = $("view");
    view.className = "view catalog-view";
    var cats = [{ id: "all", name: "Todos" }, { id: "history", name: "▶ Continuar assistindo" }, { id: "favorites", name: "★ Favoritos" }].concat(d.series_categories || []);
    var list = (d.series || []).filter(function (s) {
      var cat = S.selectedCat.series;
      if (cat === "favorites") return isFav("series", s.id);
      if (cat === "history") return !!seriesLatestEpisodeProgress(s.id);
      return cat === "all" || String(s.category_id) === String(cat);
    });
    if (S.selectedCat.series === "history") {
      list.sort(function (a, b) {
        var pa = seriesLatestEpisodeProgress(a.id);
        var pb = seriesLatestEpisodeProgress(b.id);
        return (pb ? pb.updated : 0) - (pa ? pa.updated : 0);
      });
    }

    var shown = list.slice(0, S.seriesLimit);
    var catHtml = cats.map(function (c) {
      return '<button class="cat-btn focusable ' + (String(S.selectedCat.series) === String(c.id) ? "active" : "") + ' ' + (c.id === "favorites" ? "fav" : "") + '" data-series-cat="' + esc(c.id) + '" data-key="scat-' + esc(c.id) + '"><span>' + esc(c.name) + '</span></button>';
    }).join("");

    var gridHtml = shown.map(function (s, i) {
      var lp = seriesLatestEpisodeProgress(s.id);
      return cardHtml({
        title: s.title, quality: s.quality, img: s.cover || s.poster || "",
        progress: lp && !lp.entry.completed ? lp.entry : null
      }, {
        cls: "poster",
        attrs: 'data-open-series="' + esc(s.id) + '"',
        key: "ser-" + i,
        meta: lp ? ("T" + lp.season + " E" + lp.episode_num + " · " + fmtTime(lp.entry.time)) : (catName(d.series_categories, s.category_id) || "Série")
      });
    }).join("") || '<div class="empty">Nenhuma série encontrada nesta categoria.</div>';

    var moreBtn = list.length > shown.length
      ? '<div style="margin-top:8px"><button class="btn focusable" data-click="more-series" data-key="more-series">Carregar mais (' + (list.length - shown.length) + ' restantes)</button></div>'
      : "";

    view.innerHTML =
      '<div class="split">' +
        '<div class="panel"><div class="list-head">CATEGORIAS</div>' + catHtml + '</div>' +
        '<div class="catalog-main"><div class="catalog-head"><h1>Séries</h1><span class="pill">' + list.length + ' títulos</span></div>' +
          '<div class="grid">' + gridHtml + '</div>' + moreBtn +
        '</div>' +
        '<div class="detail-pane"><div class="detail-kicker">Dica</div><div class="big">Selecione uma série</div><div class="muted">Pressione OK para escolher a temporada e o episódio desejado.</div></div>' +
      '</div>';
  }

  /* ==================== ESPORTES ==================== */
  function renderSports() {
    var d = S.data || {};
    var games = d.games || [];
    var html = '<h1>Esportes · Jogos do Dia</h1><div class="sub">Selecione um jogo: o canal transmissor abre diretamente.</div>';
    if (!games.length) {
      html += '<div class="empty">Nenhum jogo programado para hoje no momento.</div>';
    } else {
      html += '<div class="sports-grid">' + games.map(function (g, i) {
        var bcs = (g.canais || []).map(function (c) { return c.nome; }).filter(Boolean).join(" · ");
        var st = String(g.status || "HOJE").toUpperCase();
        var cls = st.indexOf("VIVO") !== -1 ? "danger" : (st.indexOf("FIM") !== -1 ? "" : "gold");
        return '<button class="box game-card focusable" data-play-game="' + i + '" data-key="game-' + i + '">' +
          '<div class="game-top"><span class="pill ' + cls + '">' + esc(st) + '</span><span class="game-time">' + esc(g.horario || "") + '</span></div>' +
          '<div class="game-teams">' + esc(g.time1 || "") + ' <span>x</span> ' + esc(g.time2 || "") + '</div>' +
          '<div class="game-comp">' + esc(g.campeonato || "Futebol") + '</div>' +
          '<div class="game-bc">📺 ' + esc(bcs || "Canal ao Vivo") + '</div>' +
        '</button>';
      }).join("") + '</div>';
    }
    $("view").innerHTML = html;
  }

  /* ==================== FAVORITOS / HISTÓRICO / BUSCA / CONFIG ==================== */
  function renderFavorites() {
    var d = S.data || {};
    var favs = Object.keys(S.favs).map(function (k) { return S.favs[k]; });
    var chs = favs.filter(function (f) { return f.type === "live"; }).map(function (f) { return findChannel(f.id); }).filter(Boolean);
    var vods = favs.filter(function (f) { return f.type === "vod"; }).map(function (f) { return findVod(f.id); }).filter(Boolean);
    var sers = favs.filter(function (f) { return f.type === "series"; }).map(function (f) { return findSeries(f.id); }).filter(Boolean);

    var html = '<h1>Favoritos</h1><div class="sub">Seus canais, filmes e séries favoritos sincronizados com a conta.</div>';
    if (!chs.length && !vods.length && !sers.length) {
      html += '<div class="empty">Você ainda não tem favoritos. Pressione ★ Favoritar em canais, filmes ou séries.</div>';
    }
    if (chs.length) {
      html += '<div class="sec-head"><h2>Canais</h2><span>' + chs.length + ' itens</span></div><div class="row home-row">' + chs.map(function (c, i) {
        return cardHtml({ title: c.name, quality: c.quality, img: c.logo || "" }, { cls: "land", attrs: 'data-play-channel="' + esc(c.id) + '"', key: "fc-" + i, meta: catName(d.live_categories, c.category_id) || "TV ao Vivo" });
      }).join("") + '</div>';
    }
    if (vods.length) {
      html += '<div class="sec-head"><h2>Filmes</h2><span>' + vods.length + ' itens</span></div><div class="row home-row">' + vods.map(function (v, i) {
        return cardHtml({ title: v.title, quality: v.quality, img: v.poster || "" }, { cls: "poster", attrs: 'data-open-vod="' + esc(v.id) + '"', key: "fv-" + i, meta: catName(d.vod_categories, v.category_id) || "Filme" });
      }).join("") + '</div>';
    }
    if (sers.length) {
      html += '<div class="sec-head"><h2>Séries</h2><span>' + sers.length + ' itens</span></div><div class="row home-row">' + sers.map(function (s, i) {
        return cardHtml({ title: s.title, quality: s.quality, img: s.cover || s.poster || "" }, { cls: "poster", attrs: 'data-open-series="' + esc(s.id) + '"', key: "fs-" + i, meta: catName(d.series_categories, s.category_id) || "Série" });
      }).join("") + '</div>';
    }
    $("view").innerHTML = html;
  }

  function renderHistory() {
    var items = [];
    if (S.lastChannel) {
      var ch = findChannel(S.lastChannel.id);
      if (ch) items.push({ type: "live", id: ch.id, title: ch.name, img: ch.logo || "", quality: ch.quality || "HD", updated: 0 });
    }
    progressEntries().forEach(function (e) { items.push(e); });

    var html = '<h1>Histórico e continuar assistindo</h1><div class="sub">Itens assistidos neste e em outros aparelhos da mesma conta · OK continua no ponto salvo.</div>';
    if (!items.length) {
      html += '<div class="empty">Nenhum item reproduzido ainda.</div>';
    } else {
      html += '<div class="history-list">' + items.slice(0, 30).map(function (m, i) {
        var pct = m.duration ? Math.round(Math.min(100, (m.time / m.duration) * 100)) : 0;
        var label = m.type === "live"
          ? "Último canal assistido"
          : (m.completed ? "Assistido" : ("Parou em " + fmtTime(m.time) + (m.duration ? " de " + fmtTime(m.duration) + " · " + pct + "%" : "")));
        var attrs = m.type === "live"
          ? 'data-play-channel="' + esc(m.id) + '"'
          : (m.type === "vod" ? 'data-open-vod="' + esc(m.id) + '"' : 'data-open-series="' + esc(m.id) + '"');
        return '<button class="ch-item focusable" ' + attrs + ' data-key="hist-' + i + '">' +
          '<span class="logo">' + (m.img ? '<img src="' + esc(m.img) + '" alt="" onerror="this.style.display=\'none\'" />' : "") + (m.type === "live" ? "TV" : esc(initials(m.title))) + '</span>' +
          '<span class="ch-main"><span class="nm">' + esc(m.title) + (m.sub ? " · " + esc(m.sub) : "") + '</span>' +
          (m.type !== "live" ? '<div class="progress-track"><div class="progress-fill" style="width:' + pct + '%"></div></div>' : "") +
          '<span class="epgline">' + esc(label) + '</span></span>' +
          '<span class="pill ' + (m.type === "live" ? "danger" : "gold") + '">' + (m.type === "live" ? "AO VIVO" : "▶ Continuar") + '</span></button>';
      }).join("") + '</div>' +
      '<div class="sec-head"><h2>Gerenciar</h2><span></span></div>' +
      '<div class="btn-row"><button class="btn danger focusable" data-click="clear-history" data-key="clear-hist">Limpar histórico local</button>' +
      '<button class="btn focusable" data-click="sync-now" data-key="sync-hist">Sincronizar agora</button></div>';
    }
    $("view").innerHTML = html;
  }

  function renderSearch() {
    var d = S.data || {};
    var q = compactText(S.searchQuery);
    var chs = q ? (d.channels || []).filter(function (c) { return compactText(c.name).indexOf(q) !== -1; }).slice(0, 20) : [];
    var vods = q ? (d.vods || []).filter(function (v) { return compactText(v.title).indexOf(q) !== -1; }).slice(0, 20) : [];
    var sers = q ? (d.series || []).filter(function (s) { return compactText(s.title).indexOf(q) !== -1; }).slice(0, 20) : [];

    var html = '<h1>Buscar</h1><div class="sub">Pesquise em canais, filmes e séries simultaneamente.</div>' +
      '<div class="search-box">' + ICONS.search + '<input id="searchInput" class="focusable" data-key="search-input" type="text" placeholder="Digite o nome do canal, filme ou série…" value="' + esc(S.searchQuery) + '" />' +
      (S.searchQuery ? '<button class="btn ghost focusable" data-click="clear-search" data-key="search-clear">Limpar</button>' : "") + '</div>';

    if (!q) {
      html += '<div class="empty">Digite pelo menos 1 caractere para pesquisar no catálogo.</div>';
    } else if (!chs.length && !vods.length && !sers.length) {
      html += '<div class="empty">Nenhum resultado encontrado para "' + esc(S.searchQuery) + '".</div>';
    } else {
      if (chs.length) {
        html += '<div class="sec-head"><h2>Canais</h2><span>' + chs.length + '</span></div><div class="ch-list">' + chs.map(function (c, i) {
          return '<button class="ch-item focusable" data-play-channel="' + esc(c.id) + '" data-key="sc-' + i + '">' +
            '<span class="logo">' + esc(initials(c.name)) + '</span><span class="ch-main"><span class="nm">' + esc(c.name) + '</span></span>' +
            '<span class="pill ' + qualityClass(c.quality) + '">' + esc(c.quality || "HD") + '</span></button>';
        }).join("") + '</div>';
      }
      if (vods.length) {
        html += '<div class="sec-head"><h2>Filmes</h2><span>' + vods.length + '</span></div><div class="row home-row">' + vods.map(function (v, i) {
          return cardHtml({ title: v.title, quality: v.quality, img: v.poster || "" }, { cls: "poster", attrs: 'data-open-vod="' + esc(v.id) + '"', key: "sv-" + i, meta: "Filme" });
        }).join("") + '</div>';
      }
      if (sers.length) {
        html += '<div class="sec-head"><h2>Séries</h2><span>' + sers.length + '</span></div><div class="row home-row">' + sers.map(function (s, i) {
          return cardHtml({ title: s.title, quality: s.quality, img: s.cover || s.poster || "" }, { cls: "poster", attrs: 'data-open-series="' + esc(s.id) + '"', key: "ss-" + i, meta: "Série" });
        }).join("") + '</div>';
      }
    }
    $("view").innerHTML = html;
    var inp = $("searchInput");
    if (inp) {
      inp.oninput = function () {
        S.searchQuery = inp.value;
        var pos = inp.selectionStart;
        renderSearch();
        var nInp = $("searchInput");
        if (nInp) { nInp.focus(); try { nInp.setSelectionRange(pos, pos); } catch (_) {} }
      };
    }
  }

  function renderSettings() {
    var d = S.data || {};
    var acc = d.account || {};
    var qualLabel = S.prefs.quality === "auto" ? "Automática" : S.prefs.quality.toUpperCase();
    var fmtLabel = S.prefs.liveFormat === "ts" ? "MPEG-TS (.ts)" : "HLS (.m3u8)";
    $("view").innerHTML =
      '<h1>Configurações</h1><div class="sub">Conta, preferências de reprodução, rede e informações do aplicativo.</div>' +
      '<div class="settings-grid">' +
        '<div class="settings-col settings-col-left">' +
          '<div class="box"><h3>Conta</h3>' +
            '<div class="kv"><span>Usuário</span><b>' + esc(acc.username || "—") + '</b></div>' +
            '<div class="kv"><span>Status</span><b class="ok-text">' + esc(acc.status || "Ativo") + '</b></div>' +
            '<div class="kv"><span>Válido até</span><b>' + esc(formatExpireDate(acc.expires_at)) + '</b></div>' +
          '</div>' +
          '<div class="box"><h3>Preferências</h3>' +
            '<div class="kv"><span>Agrupamento de canais</span><b>' + (S.prefs.grouping === "smart" ? "Inteligente" : "Padrão") + '</b></div>' +
            '<div class="kv"><span>Qualidade preferida</span><b>' + esc(qualLabel) + '</b></div>' +
            '<div class="kv"><span>Troca automática de fonte</span><b>' + (S.prefs.failover === "on" ? "Ativada" : "Desativada") + '</b></div>' +
            '<div class="kv"><span>Formato TV ao Vivo</span><b>' + esc(fmtLabel) + '</b></div>' +
            '<div class="btn-row" style="margin-top:10px">' +
              '<button class="btn focusable" data-click="toggle-group" data-key="set-grp">Agrupamento</button>' +
              '<button class="btn focusable" data-click="cycle-quality" data-key="set-q">Qualidade</button>' +
              '<button class="btn focusable" data-click="toggle-failover" data-key="set-fo">Troca automática</button>' +
              '<button class="btn focusable" data-click="toggle-livefmt" data-key="set-fmt">Formato Live</button>' +
            '</div>' +
          '</div>' +
        '</div>' +
        '<div class="settings-col settings-col-right">' +
          '<div class="box"><h3>Rede &amp; Diagnóstico</h3>' +
            '<div class="kv"><span>Roteamento de Mídia</span><b class="ok-text">Conexão Direta (302)</b></div>' +
            '<div class="kv"><span>Painel Unificado</span><b>Conectado</b></div>' +
            '<div class="btn-row" style="margin-top:10px">' +
              '<button class="btn primary focusable" data-click="sync-now" data-key="set-sync">Sincronizar catálogo</button>' +
              '<button class="btn focusable" data-click="speedtest" data-key="set-spd">Teste de Velocidade</button>' +
            '</div>' +
          '</div>' +
          '<div class="box"><h3>Aplicativo</h3>' +
            '<div class="kv"><span>Versão</span><b>v' + esc(d.version || APP_VERSION) + '</b></div>' +
            '<div class="kv"><span>MAC</span><b>' + esc(S.mac) + '</b></div>' +
            '<div class="kv"><span>Dispositivo</span><b>' + esc(detectClientLabel()) + '</b></div>' +
            '<div class="btn-row" style="margin-top:10px"><button class="btn danger focusable" data-click="clear-all" data-key="set-clr">Limpar dados locais</button></div>' +
          '</div>' +
        '</div>' +
      '</div>';
  }

  /* ==================== MODAL DE DETALHES (FILME / SÉRIE) ==================== */
  function openVodModal(id) {
    var v = findVod(id);
    if (!v) {
      if (!S.catalogLoaded.vod) {
        toast("⏳ Carregando detalhes do filme…");
        ensureCatalog("vod").then(function () { if (findVod(id)) openVodModal(id); });
      }
      return;
    }
    S.modal = { type: "vod", item: v, detail: S.vodDetailCache[String(id)] || null };
    paintModal();
    if (!S.modal.detail) {
      fetch("/api/app/vod-info?device_id=" + encodeURIComponent(S.mac) + "&id=" + encodeURIComponent(id))
        .then(function (r) { return r.json(); })
        .then(function (res) {
          if (res && res.detail) {
            S.vodDetailCache[String(id)] = res.detail;
            if (S.modal && S.modal.type === "vod" && String(S.modal.item.id) === String(id)) {
              S.modal.detail = res.detail;
              paintModal();
            }
          }
        }).catch(function () {});
    }
  }

  function openSeriesModal(id) {
    var s = findSeries(id);
    if (!s) {
      if (!S.catalogLoaded.series) {
        toast("⏳ Carregando detalhes da série…");
        ensureCatalog("series").then(function () { if (findSeries(id)) openSeriesModal(id); });
      }
      return;
    }
    S.modal = { type: "series", item: s, detail: S.seriesDetailCache[String(id)] || null };
    S.modalSeason = null;
    paintModal();
    if (!S.modal.detail) {
      fetch("/api/app/series-info?device_id=" + encodeURIComponent(S.mac) + "&id=" + encodeURIComponent(id))
        .then(function (r) { return r.json(); })
        .then(function (res) {
          if (res && res.detail) {
            S.seriesDetailCache[String(id)] = res.detail;
            if (S.modal && S.modal.type === "series" && String(S.modal.item.id) === String(id)) {
              S.modal.detail = res.detail;
              paintModal();
            }
          }
        }).catch(function () {});
    }
  }

  function closeModal() {
    S.modal = null;
    $("modal").classList.remove("on");
    $("modal").innerHTML = "";
    focusFirst();
  }

  function paintModal() {
    var box = $("modal");
    var m = S.modal;
    if (!m) { closeModal(); return; }
    if (m.type === "vod") {
      var v = m.item;
      var dt = m.detail || {};
      var pr = S.progress["vod:" + v.id];
      var fav = isFav("vod", v.id);
      var metaLine = [dt.release_date, dt.genre, dt.duration, dt.rating ? ("★ " + dt.rating) : "", v.quality || "HD"].filter(Boolean).join(" · ");
      box.innerHTML =
        '<div class="modal-card">' +
          '<div class="modal-head"><div><h2>' + esc(v.title) + '</h2><div class="muted">' + esc(metaLine) + '</div></div>' +
          '<button class="btn ghost focusable" data-click="close-modal" data-key="m-close">✕</button></div>' +
          '<div class="plot">' + esc(dt.plot || "Carregando sinopse…") + '</div>' +
          '<div class="btn-row modal-actions">' +
            '<button class="btn primary focusable" data-play-vod="' + esc(v.id) + '" data-from-start="0" data-key="m-play">' + (pr && !pr.completed && pr.time > 5 ? "▶ Continuar (" + fmtTime(pr.time) + ")" : "▶ Assistir agora") + '</button>' +
            (pr && !pr.completed && pr.time > 5 ? '<button class="btn focusable" data-play-vod="' + esc(v.id) + '" data-from-start="1" data-key="m-restart">↺ Recomeçar</button>' : "") +
            '<button class="btn focusable" data-fav-toggle="vod:' + esc(v.id) + '" data-fav-title="' + esc(v.title) + '" data-key="m-fav">' + (fav ? "★ Remover favorito" : "☆ Favoritar") + '</button>' +
          '</div>' +
        '</div>';
    } else {
      var sr = m.item;
      var sdt = m.detail || null;
      var favS = isFav("series", sr.id);
      var seasons = (sdt && sdt.seasons) || [];
      if (!S.modalSeason && seasons.length) S.modalSeason = seasons[0];
      var eps = sdt ? (sdt.episodes || []).filter(function (e) { return String(e.season) === String(S.modalSeason); }) : [];
      var lp = seriesLatestEpisodeProgress(sr.id);
      var sMeta = sdt ? [sdt.genre, sdt.rating ? ("★ " + sdt.rating) : "", seasons.length + " Temporada(s)"].filter(Boolean).join(" · ") : "Carregando temporadas e episódios…";

      box.innerHTML =
        '<div class="modal-card">' +
          '<div class="modal-head"><div><h2>' + esc(sr.title) + '</h2><div class="muted">' + esc(sMeta) + '</div></div>' +
          '<button class="btn ghost focusable" data-click="close-modal" data-key="m-close">✕</button></div>' +
          '<div class="plot">' + esc((sdt && sdt.plot) || sr.plot || "") + '</div>' +
          '<div class="btn-row modal-actions">' +
            (lp ? '<button class="btn primary focusable" data-play-ep="' + esc(sr.id) + '|' + esc(lp.season) + '|' + esc(lp.episode_num) + '" data-from-start="0" data-key="m-cont">▶ Continuar T' + esc(lp.season) + ' E' + esc(lp.episode_num) + ' (' + fmtTime(lp.entry.time) + ')</button>' : (eps[0] ? '<button class="btn primary focusable" data-play-ep="' + esc(sr.id) + '|' + esc(eps[0].season) + '|' + esc(eps[0].episode_num) + '" data-from-start="1" data-key="m-play">▶ Assistir T' + esc(eps[0].season) + ' E' + esc(eps[0].episode_num) + '</button>' : "")) +
            '<button class="btn focusable" data-fav-toggle="series:' + esc(sr.id) + '" data-fav-title="' + esc(sr.title) + '" data-key="m-fav">' + (favS ? "★ Remover favorito" : "☆ Favoritar") + '</button>' +
          '</div>' +
          (seasons.length ? '<div class="btn-row modal-actions">' + seasons.map(function (sn, i) {
            return '<button class="btn ' + (String(sn) === String(S.modalSeason) ? "primary" : "") + ' focusable" data-modal-season="' + esc(sn) + '" data-key="ms-' + i + '">Temporada ' + esc(sn) + '</button>';
          }).join("") + '</div>' : "") +
          '<div class="episode-list">' + (eps.map(function (ep, i) {
            var epPr = S.progress["ep:" + sr.id + ":" + ep.season + ":" + ep.episode_num];
            var badge = epPr && epPr.completed ? '<span class="pill ok">✓ Assistido</span>' : (epPr && epPr.time > 5 ? '<span class="pill gold">⏸ ' + fmtTime(epPr.time) + '</span>' : '<span class="pill">▶</span>');
            return '<button class="ch-item focusable" data-play-ep="' + esc(sr.id) + '|' + esc(ep.season) + '|' + esc(ep.episode_num) + '" data-from-start="0" data-key="ep-' + i + '">' +
              '<span class="logo">' + esc(ep.episode_num) + '</span>' +
              '<span class="ch-main"><span class="nm">' + esc(ep.title) + '</span><span class="epgline">' + esc(ep.duration || "") + '</span></span>' +
              badge + '</button>';
          }).join("") || (sdt ? '<div class="empty">Nenhum episódio nesta temporada.</div>' : '<div class="empty">⏳ Carregando episódios…</div>')) + '</div>' +
        '</div>';
    }
    box.classList.add("on");
    focusFirst();
  }

  /* ==================== PLAYER & FAILOVER ==================== */
  var osdHideTimer = null;
  var progressSyncTimer = null;
  var trafficTimer = null;

  function showOsd() {
    var pl = $("player");
    if (!pl) return;
    pl.classList.remove("info-off");
    clearTimeout(osdHideTimer);
    if (S.player.playing && !S.player.drawerOpen && !S.player.ended) {
      osdHideTimer = setTimeout(function () {
        if (S.player.open && S.player.playing && !S.player.drawerOpen && !S.player.ended) {
          pl.classList.add("info-off");
        }
      }, 4000);
    }
  }

  function destroyVideo() {
    clearTimeout(S.liveRetryTimer);
    clearInterval(trafficTimer);
    clearInterval(progressSyncTimer);
    if (S.hls) { try { S.hls.destroy(); } catch (_) {} S.hls = null; }
    var v = $("pVideo");
    if (v) {
      v.onplaying = null;
      v.onerror = null;
      v.ontimeupdate = null;
      v.onended = null;
      v.onwaiting = null;
      try { v.pause(); v.removeAttribute("src"); v.load(); } catch (_) {}
    }
    $("player").classList.remove("has-video", "playing-real");
  }

  function normalizeStreamUrl(u) {
    if (!u) return "";
    if (/^http:\/\//i.test(u) && location.protocol === "https:") {
      return u.replace(/^http:\/\//i, "https://");
    }
    return u;
  }

  function buildChannelSources(ch) {
    var fmt = S.prefs.liveFormat === "ts" ? "ts" : "hls";
    var list = [];
    var pushSource = function (u, q) {
      if (!u) return;
      var fixed = u;
      if (fmt === "ts") fixed = fixed.replace(/\.m3u8(\?|$)/i, ".ts$1");
      list.push({ url: fixed, quality: q || "HD" });
    };
    if (ch.variants && ch.variants.length) {
      ch.variants.forEach(function (v) {
        pushSource(v.primary_url, v.quality);
        (v.backup_urls || []).forEach(function (b) { pushSource(b, v.quality); });
      });
    } else {
      pushSource(ch.primary_url, ch.quality);
      (ch.backup_urls || []).forEach(function (b) { pushSource(b, ch.quality); });
    }
    return list;
  }

  function openPlayer(meta, sources, fromStart) {
    pushNavGuard();
    destroyVideo();
    S.player.open = true;
    S.player.meta = meta;
    S.player.playing = false;
    S.player.ended = false;
    S.player.drawerOpen = false;
    S.player.speed = 1;
    $("playerDrawer").innerHTML = "";
    var pl = $("player");
    pl.classList.add("on");
    pl.classList.toggle("live-mode", meta.type === "live");
    $("pLive").style.display = meta.type === "live" ? "flex" : "none";
    $("pEpisodesBtn").style.display = meta.type === "episode" ? "inline-flex" : "none";
    $("pTitle").textContent = meta.title;
    $("pOsdTitle").textContent = meta.title;
    $("pOsdSub").textContent = meta.sub || "";
    $("pState").textContent = "Conectando…";
    $("pQuality").textContent = meta.quality || "HD";
    $("pTraffic").textContent = "0.0 Mbps";
    $("pPlayBtn").innerHTML = ICONS.pause + " Pausar";
    $("pSpeedBtn").textContent = "1x";
    showOsd();

    pushHistory(meta.type === "episode"
      ? { type: "series", id: meta.series_id, title: meta.seriesTitle, poster: meta.poster }
      : { type: meta.type, id: meta.id, title: meta.title, poster: meta.poster, category_id: meta.category_id });

    if (meta.type === "live") reportEvent("play_channel", meta.title, { media_type: "TV ao Vivo" });
    else if (meta.type === "vod") reportEvent("play_movie", meta.title, { media_type: "Filme" });
    else reportEvent("play_series", meta.title, { media_type: "Série", series_name: meta.seriesTitle, episode_name: meta.sub });

    playSourceAt(sources, 0, meta, !!fromStart);
    focusFirst();
  }

  function playSourceAt(sources, idx, meta, fromStart) {
    if (!S.player.open) return;
    if (idx >= sources.length) {
      $("pState").textContent = meta.type === "live" ? "Canal indisponível no momento." : "Conteúdo indisponível no momento.";
      reportError("PlaybackFailed", "Todas as fontes falharam", "", meta.title, sources[0] ? sources[0].url : "");
      return;
    }
    var entry = sources[idx];
    var rawUrl = typeof entry === "string" ? entry : entry.url;
    var src = normalizeStreamUrl(rawUrl);
    var qLabel = (typeof entry === "object" && entry.quality) ? entry.quality : (meta.quality || "HD");
    $("pQuality").textContent = qLabel;
    $("pQuality").className = "q " + qualityClass(qLabel);

    var v = $("pVideo");
    var isLive = meta.type === "live";
    var isHls = rawUrl.toLowerCase().indexOf(".m3u8") !== -1 || (isLive && S.prefs.liveFormat !== "ts");
    var ua = (navigator.userAgent || "").toLowerCase();
    var isSmartTv = ua.indexOf("web0s") !== -1 || ua.indexOf("webos") !== -1 || ua.indexOf("tizen") !== -1 || ua.indexOf("smarttv") !== -1;
    var canNativeHls = !!(v.canPlayType && (v.canPlayType("application/vnd.apple.mpegurl") || v.canPlayType("application/x-mpegurl")));
    var preferNativeHls = isHls && isSmartTv && canNativeHls && !window._forceHlsJsFallback;
    var switched = false;
    var stallStamps = [];
    var stallTimer = null;

    var trySwitch = function (reason) {
      if (switched || S.prefs.failover !== "on" || idx + 1 >= sources.length) return false;
      switched = true;
      clearTimeout(stallTimer);
      toast(reason + " · Trocando fonte…");
      playSourceAt(sources, idx + 1, meta, fromStart);
      return true;
    };

    var resumeDone = false;
    var applyResume = function () {
      if (resumeDone || isLive || fromStart) return;
      resumeDone = true;
      var saved = S.progress[progressKey(meta)];
      if (saved && saved.time > 5 && !saved.completed && isFinite(v.duration) && saved.time < v.duration - 8) {
        v.currentTime = saved.time;
        toast("Continuando de " + fmtTime(saved.time));
      }
    };

    $("player").classList.add("has-video");
    v.onplaying = function () {
      S.player.playing = true;
      $("player").classList.add("playing-real");
      $("pState").textContent = "";
      $("pPlayBtn").innerHTML = ICONS.pause + " Pausar";
      if (v.videoHeight) {
        var hq = v.videoHeight >= 2000 ? "4K" : (v.videoHeight >= 1000 ? "FHD" : (v.videoHeight >= 700 ? "HD" : "SD"));
        $("pQuality").textContent = hq;
        $("pQuality").className = "q " + qualityClass(hq);
      }
      applyResume();
      showOsd();
    };
    v.ontimeupdate = function () {
      if (isLive) return;
      var cur = v.currentTime || 0;
      var dur = v.duration || 0;
      S.player.pos = cur;
      S.player.dur = dur;
      $("pTime").textContent = fmtTime(cur) + " / " + fmtTime(dur);
      $("pProgress").style.width = (dur > 0 ? Math.min(100, (cur / dur) * 100) : 0) + "%";
    };
    v.onended = function () {
      if (!isLive) {
        S.player.ended = true;
        savePlaybackProgress(v.duration || S.player.pos, v.duration || 0, true);
        if (meta.type === "episode") playNextEpisode();
        else closePlayer();
      }
    };

    if (!isLive) {
      progressSyncTimer = setInterval(function () {
        if (S.player.open && !v.paused && v.currentTime > 1) {
          savePlaybackProgress(v.currentTime, v.duration || 0, true);
        }
      }, 15000);
    }

    var lastBytes = 0;
    var lastTs = Date.now();
    trafficTimer = setInterval(function () {
      if (!S.player.open) return;
      var now = Date.now();
      var dt = Math.max(0.5, (now - lastTs) / 1000);
      lastTs = now;
      if (v.webkitVideoDecodedByteCount != null && v.webkitVideoDecodedByteCount > lastBytes) {
        var mbps = ((v.webkitVideoDecodedByteCount - lastBytes) * 8) / (dt * 1000000);
        lastBytes = v.webkitVideoDecodedByteCount;
        $("pTraffic").textContent = mbps.toFixed(1) + " Mbps";
      } else if (S.hls && S.hls.bandwidthEstimate) {
        $("pTraffic").textContent = (S.hls.bandwidthEstimate / 1000000).toFixed(1) + " Mbps";
      }
    }, 2000);

    if (isHls && !preferNativeHls && window.Hls && window.Hls.isSupported()) {
      if (S.hls) { try { S.hls.destroy(); } catch (_) {} }
      var h = new Hls({ enableWorker: false, lowLatencyMode: false, backBufferLength: isLive ? 12 : 30, maxBufferLength: isLive ? 20 : 30 });
      S.hls = h;
      h.loadSource(src);
      h.attachMedia(v);
      h.on(Hls.Events.MANIFEST_PARSED, function () {
        S.player.audioTracks = h.audioTracks || [];
        S.player.subTracks = h.subtitleTracks || [];
        v.play().catch(function () {});
      });
      h.on(Hls.Events.FRAG_LOADED, function (_, data) {
        if (data && data.stats && data.stats.total && data.stats.loading) {
          var ms = Math.max(10, (data.stats.loading.end || Date.now()) - (data.stats.loading.start || Date.now()));
          var mbps = (data.stats.total * 8) / (ms * 1000);
          $("pTraffic").textContent = mbps.toFixed(1) + " Mbps";
        }
      });
      h.on(Hls.Events.ERROR, function (_, data) {
        if (switched) return;
        if (isLive && !data.fatal && (data.details === Hls.ErrorDetails.BUFFER_STALLED_ERROR || data.details === Hls.ErrorDetails.BUFFER_NUDGE_ON_STALL)) {
          var now = Date.now();
          stallStamps.push(now);
          stallStamps = stallStamps.filter(function (ts) { return now - ts <= 20000; });
          if (stallStamps.length >= 3 && trySwitch("Intermitência detectada")) return;
        }
        if (data.fatal) {
          if (data.type === Hls.ErrorTypes.MEDIA_ERROR && !h._rec) {
            h._rec = true; h.recoverMediaError(); return;
          }
          var code = data.response && data.response.code ? Number(data.response.code) : 0;
          if (code === 401 || code === 403 || code === 404 || code === 423 || code === 451) {
            reportEvent("cdn_proxy_blocked", meta.title, { error_code: code, error_message: "Bloqueio CDN Proxy HTTP " + code });
          }
          if (!trySwitch("Falha na fonte")) {
            if (isLive) {
              $("pState").textContent = "Reconectando…";
              S.liveRetryTimer = setTimeout(function () { playSourceAt(sources, 0, meta, fromStart); }, 1800);
            } else {
              $("pState").textContent = "Erro ao reproduzir.";
            }
          }
        }
      });
    } else {
      v.preload = "auto";
      v.src = src;
      v.onerror = function () {
        if (preferNativeHls && window.Hls && window.Hls.isSupported() && !switched) {
          window._forceHlsJsFallback = true;
          playSourceAt(sources, idx, meta, fromStart);
          return;
        }
        if (!trySwitch("Erro na fonte")) $("pState").textContent = "Erro ao reproduzir.";
      };
      v.play().catch(function () {});
    }
  }

  function closePlayer() {
    var v = $("pVideo");
    if (S.player.meta && S.player.meta.type !== "live" && v && v.currentTime > 1) {
      savePlaybackProgress(v.currentTime, v.duration || 0, true);
    }
    destroyVideo();
    S.player.open = false;
    S.player.drawerOpen = false;
    $("player").classList.remove("on");
    $("playerDrawer").innerHTML = "";
    renderScreen();
    focusFirst();
  }

  function playChannelById(id) {
    var ch = findChannel(id);
    if (!ch) return;
    var sources = buildChannelSources(ch);
    openPlayer({ type: "live", id: ch.id, title: ch.name, sub: catName((S.data && S.data.live_categories) || [], ch.category_id) || "TV ao Vivo", quality: ch.quality || "HD", category_id: ch.category_id }, sources, true);
  }

  function playVodById(id, fromStart) {
    var v = findVod(id);
    if (!v) return;
    closeModal();
    var sources = [{ url: v.stream_url, quality: v.quality || "HD" }].concat((v.backup_urls || []).map(function (b) { return { url: b, quality: v.quality || "HD" }; }));
    openPlayer({ type: "vod", id: v.id, title: v.title, sub: "Filme", quality: v.quality || "HD", poster: v.poster || "" }, sources, fromStart);
  }

  function playEpisodeBySpec(spec, fromStart) {
    var parts = String(spec).split("|");
    var sid = parts[0], sn = parts[1], en = parts[2];
    var dt = S.seriesDetailCache[sid] || (S.modal && S.modal.detail);
    var sr = findSeries(sid);
    if (!dt || !sr) return;
    var ep = (dt.episodes || []).find(function (e) { return String(e.season) === String(sn) && String(e.episode_num) === String(en); });
    if (!ep) return;
    closeModal();
    var sources = [{ url: ep.stream_url, quality: sr.quality || "HD" }].concat((ep.backup_urls || []).map(function (b) { return { url: b, quality: sr.quality || "HD" }; }));
    openPlayer({
      type: "episode", id: ep.id, series_id: sr.id, season: ep.season, episode_num: ep.episode_num,
      title: sr.title, seriesTitle: sr.title, sub: "T" + ep.season + " E" + ep.episode_num + " · " + ep.title,
      quality: sr.quality || "HD", poster: sr.cover || sr.poster || ""
    }, sources, fromStart);
  }

  function isDuplicateEpisode(cur, cand) {
    if (!cur || !cand) return false;
    if (cur.id && cand.id && String(cur.id) === String(cand.id)) return true;
    var cu = String(cur.stream_url || cur.primary_url || "").trim();
    var nu = String(cand.stream_url || cand.primary_url || "").trim();
    if (cu && cu === nu) return true;
    return String(cur.season || "") === String(cand.season || "") &&
      String(cur.episode_num || "") !== "" &&
      String(cur.episode_num || "") !== "0" &&
      String(cur.episode_num || "") === String(cand.episode_num || "");
  }

  function playNextEpisode() {
    var m = S.player.meta;
    if (!m || m.type !== "episode") return;
    var dt = S.seriesDetailCache[String(m.series_id)];
    if (!dt || !dt.episodes) return closePlayer();
    var idx = dt.episodes.findIndex(function (e) { return String(e.season) === String(m.season) && String(e.episode_num) === String(m.episode_num); });
    var cur = idx >= 0 ? dt.episodes[idx] : m;
    for (var i = (idx >= 0 ? idx + 1 : 0); i < dt.episodes.length; i++) {
      var nx = dt.episodes[i];
      var url = String((nx && (nx.stream_url || nx.primary_url)) || "").trim();
      if (url && !isDuplicateEpisode(cur, nx)) {
        playEpisodeBySpec(m.series_id + "|" + nx.season + "|" + nx.episode_num, true);
        return;
      }
    }
    closePlayer();
  }

  function togglePlayerDrawer(kind) {
    var box = $("playerDrawer");
    if (S.player.drawerOpen && S.player.drawerKind === kind) {
      S.player.drawerOpen = false;
      box.innerHTML = "";
      showOsd();
      return;
    }
    S.player.drawerOpen = true;
    S.player.drawerKind = kind;
    var m = S.player.meta;
    if (kind === "episodes" && m && m.type === "episode") {
      var dt = S.seriesDetailCache[String(m.series_id)];
      if (!dt) return;
      var eps = (dt.episodes || []).filter(function (e) { return String(e.season) === String(m.season); });
      box.innerHTML =
        '<div class="drawer-card"><div class="drawer-head"><b>Temporada ' + esc(m.season) + '</b><button class="btn ghost focusable" data-player-action="close-drawer" data-key="dr-cls">✕</button></div>' +
        '<div class="drawer-eps">' + eps.map(function (ep, i) {
          var isCur = String(ep.episode_num) === String(m.episode_num);
          return '<button class="ep-drawer focusable ' + (isCur ? "cur" : "") + '" data-play-ep="' + esc(m.series_id + "|" + ep.season + "|" + ep.episode_num) + '" data-from-start="1" data-key="dep-' + i + '">' +
            '<span class="ep-num">' + esc(ep.episode_num) + '</span>' +
            '<span class="ep-info"><b>' + esc(ep.title) + '</b><small>' + esc(ep.duration || "") + '</small></span></button>';
        }).join("") + '</div></div>';
      focusFirst();
    }
  }

  /* ==================== FOCO D-PAD & EVENTOS ==================== */
  function getFocusables() {
    var scope = S.player.open ? $("player") : (S.modal ? $("modal") : ($("activation").style.display === "flex" ? $("activation") : $("appRoot")));
    var all = Array.prototype.slice.call(scope.querySelectorAll(".focusable"));
    return all.filter(function (el) { return el.offsetParent !== null; });
  }

  function focusEl(el) {
    if (!el) return;
    document.querySelectorAll(".focusable.focused").forEach(function (x) { x.classList.remove("focused"); });
    el.classList.add("focused");
    try { el.focus(); } catch (_) {}
    try { el.scrollIntoView({ block: "nearest", inline: "nearest" }); } catch (_) {}
    if (S.screen === "live" && el.dataset && el.dataset.selectChannel && String(S.activeChannelId) !== String(el.dataset.selectChannel)) {
      S.activeChannelId = el.dataset.selectChannel;
      document.querySelectorAll(".ch-item.active").forEach(function (x) { x.classList.remove("active"); });
      el.classList.add("active");
      renderLiveDetailPane(findChannel(S.activeChannelId));
    }
  }

  function focusFirst() {
    setTimeout(function () {
      var list = getFocusables();
      var active = list.find(function (el) { return el.classList.contains("active") || el.classList.contains("primary"); });
      focusEl(active || list[0]);
    }, 30);
  }

  function moveFocus(dir) {
    var list = getFocusables();
    if (!list.length) return;
    var cur = document.querySelector(".focusable.focused") || document.activeElement;
    var idx = list.indexOf(cur);
    if (idx === -1) { focusEl(list[0]); return; }
    var cr = cur.getBoundingClientRect();
    var cx = cr.left + cr.width / 2;
    var cy = cr.top + cr.height / 2;
    var best = null, bestScore = 1e9;
    list.forEach(function (el) {
      if (el === cur) return;
      var r = el.getBoundingClientRect();
      var ex = r.left + r.width / 2;
      var ey = r.top + r.height / 2;
      var dx = ex - cx, dy = ey - cy;
      var valid = (dir === "right" && dx > 10) || (dir === "left" && dx < -10) || (dir === "down" && dy > 10) || (dir === "up" && dy < -10);
      if (!valid) return;
      var primary = (dir === "left" || dir === "right") ? Math.abs(dx) : Math.abs(dy);
      var ortho = (dir === "left" || dir === "right") ? Math.abs(dy) : Math.abs(dx);
      var score = primary + ortho * 2.5;
      if (score < bestScore) { bestScore = score; best = el; }
    });
    if (best) {
      focusEl(best);
      if (dir === "up" && !S.player.open && !S.modal && S.screen === "home") {
        var viewEl = $("view");
        if (viewEl && viewEl.contains(best)) {
          var aboveInView = false;
          var br = best.getBoundingClientRect();
          list.forEach(function (other) {
            if (other !== best && viewEl.contains(other)) {
              var or = other.getBoundingClientRect();
              if (or.top + or.height / 2 < br.top - 10) aboveInView = true;
            }
          });
          if (!aboveInView) viewEl.scrollTop = 0;
        }
      }
    } else if (dir === "up" && !S.player.open && !S.modal && S.screen === "home") {
      var vTop = $("view");
      if (vTop) vTop.scrollTop = 0;
    }
  }

  function pushNavGuard() {
    try {
      if (window.history && window.history.pushState) {
        window.history.pushState({ pm: 1 }, "", window.location.href);
      }
    } catch (_) {}
  }

  function handleBack() {
    if (S.player.open) {
      if (S.player.drawerOpen) { togglePlayerDrawer(S.player.drawerKind); return; }
      closePlayer();
      return true;
    }
    if (S.modal) { closeModal(); return true; }
    if (S.screen !== "home") { setScreen("home"); return true; }
    return false;
  }

  window.addEventListener("popstate", function () {
    if (handleBack()) {
      pushNavGuard();
    } else {
      pushNavGuard();
    }
  });

  document.addEventListener("click", function (ev) {
    var t = ev.target && ev.target.closest ? ev.target.closest(".focusable, [data-nav], [data-click], [data-play-channel], [data-select-channel], [data-open-vod], [data-open-series], [data-play-vod], [data-play-ep], [data-play-game], [data-fav-toggle], [data-player-action], [data-live-cat], [data-vod-cat], [data-series-cat], [data-modal-season]") : null;
    if (!t) {
      if (S.player.open) showOsd();
      return;
    }
    if (t.dataset.nav) return setScreen(t.dataset.nav);
    if (t.dataset.liveCat) { S.selectedCat.live = t.dataset.liveCat; renderLive(); focusFirst(); return; }
    if (t.dataset.vodCat) { S.selectedCat.vod = t.dataset.vodCat; S.vodLimit = 60; renderVod(); focusFirst(); return; }
    if (t.dataset.seriesCat) { S.selectedCat.series = t.dataset.seriesCat; S.seriesLimit = 60; renderSeries(); focusFirst(); return; }
    if (t.dataset.playChannel) {
      if (t.dataset.selectChannel) S.activeChannelId = t.dataset.selectChannel;
      return playChannelById(t.dataset.playChannel);
    }
    if (t.dataset.selectChannel) {
      S.activeChannelId = t.dataset.selectChannel;
      document.querySelectorAll(".ch-item.active").forEach(function (x) { x.classList.remove("active"); });
      t.classList.add("active");
      renderLiveDetailPane(findChannel(S.activeChannelId));
      return;
    }
    if (t.dataset.openVod) return openVodModal(t.dataset.openVod);
    if (t.dataset.openSeries) return openSeriesModal(t.dataset.openSeries);
    if (t.dataset.playVod) return playVodById(t.dataset.playVod, t.dataset.fromStart === "1");
    if (t.dataset.playEp) return playEpisodeBySpec(t.dataset.playEp, t.dataset.fromStart === "1");
    if (t.dataset.modalSeason) { S.modalSeason = t.dataset.modalSeason; paintModal(); return; }
    if (t.dataset.favToggle) {
      var fp = t.dataset.favToggle.split(":");
      toggleFav(fp[0], fp[1], t.dataset.favTitle || "");
      if (S.modal) paintModal();
      else if (S.screen === "live") renderLiveDetailPane(findChannel(S.activeChannelId));
      else if (S.screen === "favorites") renderFavorites();
      return;
    }
    if (t.dataset.playGame !== undefined) {
      var g = (S.data && S.data.games || [])[Number(t.dataset.playGame)];
      if (!g) return;
      var chs = (S.data && S.data.channels) || [];
      var matched = null;
      (g.canais || []).some(function (bc) {
        var bn = normalizeText(bc.nome);
        matched = chs.find(function (c) { var cn = normalizeText(c.name); return cn.indexOf(bn) !== -1 || bn.indexOf(cn) !== -1; });
        return !!matched;
      });
      if (matched) playChannelById(matched.id);
      else toast("Canal transmissor não encontrado na sua grade.");
      return;
    }
    if (t.dataset.playerAction) {
      var act = t.dataset.playerAction;
      var v = $("pVideo");
      showOsd();
      if (act === "back") return closePlayer();
      if (act === "close-drawer") return togglePlayerDrawer(S.player.drawerKind);
      if (act === "episodes") return togglePlayerDrawer("episodes");
      if (act === "play" && v) {
        if (v.paused) { v.play().catch(function () {}); $("pPlayBtn").innerHTML = ICONS.pause + " Pausar"; }
        else { v.pause(); $("pPlayBtn").innerHTML = ICONS.play + " Continuar"; savePlaybackProgress(v.currentTime, v.duration || 0, true); }
        return;
      }
      if (act === "rew" && v) { v.currentTime = Math.max(0, (v.currentTime || 0) - 10); return; }
      if (act === "ff" && v) { v.currentTime = Math.min(v.duration || 1e9, (v.currentTime || 0) + 10); return; }
      if (act === "speed" && v) {
        var spds = [1, 1.25, 1.5, 2];
        var next = spds[(spds.indexOf(S.player.speed) + 1) % spds.length];
        S.player.speed = next;
        v.playbackRate = next;
        $("pSpeedBtn").textContent = next + "x";
        return;
      }
      if (act === "audio" && S.hls && S.hls.audioTracks && S.hls.audioTracks.length > 1) {
        S.player.audioIdx = (S.player.audioIdx + 1) % S.hls.audioTracks.length;
        S.hls.audioTrack = S.player.audioIdx;
        $("pAudioBtn").textContent = "Áudio: " + (S.hls.audioTracks[S.player.audioIdx].name || ("Faixa " + (S.player.audioIdx + 1)));
        return;
      }
      if (act === "subtitle" && S.hls && S.hls.subtitleTracks && S.hls.subtitleTracks.length) {
        S.player.subIdx = S.player.subIdx + 1 >= S.hls.subtitleTracks.length ? -1 : S.player.subIdx + 1;
        S.hls.subtitleTrack = S.player.subIdx;
        $("pSubtitleBtn").textContent = S.player.subIdx === -1 ? "Legenda: Desligada" : ("Legenda: " + (S.hls.subtitleTracks[S.player.subIdx].name || ("#" + (S.player.subIdx + 1))));
        return;
      }
      return;
    }
    if (t.dataset.click) {
      var c = t.dataset.click;
      if (c === "close-modal") return closeModal();
      if (c === "more-vod") { S.vodLimit += 60; renderVod(); return; }
      if (c === "more-series") { S.seriesLimit += 60; renderSeries(); return; }
      if (c === "clear-search") { S.searchQuery = ""; renderSearch(); return; }
      if (c === "clear-history") { S.history = []; S.progress = {}; writeJSON("pm_hist", []); writeJSON("pm_progress", {}); renderHistory(); return; }
      if (c === "sync-now") { bootstrap(true); return; }
      if (c === "speedtest") { window.location.href = "/plugins/speedtest.html?device_id=" + encodeURIComponent(S.mac) + "&return_to=/app/index.html"; return; }
      if (c === "toggle-group") { S.prefs.grouping = S.prefs.grouping === "smart" ? "standard" : "smart"; savePrefs(); renderSettings(); return; }
      if (c === "cycle-quality") { var qs = ["auto", "fhd", "hd", "sd"]; S.prefs.quality = qs[(qs.indexOf(S.prefs.quality) + 1) % qs.length]; savePrefs(); renderSettings(); return; }
      if (c === "toggle-failover") { S.prefs.failover = S.prefs.failover === "on" ? "off" : "on"; savePrefs(); renderSettings(); return; }
      if (c === "toggle-livefmt") { S.prefs.liveFormat = S.prefs.liveFormat === "hls" ? "ts" : "hls"; savePrefs(); renderSettings(); return; }
      if (c === "clear-all") { try { localStorage.clear(); } catch (_) {} toast("Dados locais limpos!"); setTimeout(function () { location.reload(); }, 600); return; }
    }
  });

  document.addEventListener("keydown", function (ev) {
    var code = ev.keyCode || ev.which;
    var activeTag = (document.activeElement && document.activeElement.tagName) || "";
    if (activeTag === "INPUT" && code !== 27 && code !== 461 && code !== 10009) return;
    if (code === 37) { ev.preventDefault(); moveFocus("left"); }
    else if (code === 39) { ev.preventDefault(); moveFocus("right"); }
    else if (code === 38) { ev.preventDefault(); moveFocus("up"); }
    else if (code === 40) { ev.preventDefault(); moveFocus("down"); }
    else if (code === 13) {
      ev.preventDefault();
      if (S.player.open && $("player").classList.contains("info-off")) { showOsd(); return; }
      var f = document.querySelector(".focusable.focused") || document.activeElement;
      if (f && f.click) f.click();
    } else if (code === 8 || code === 27 || code === 166 || code === 461 || code === 10009 || ev.key === "XF86Back" || ev.key === "BrowserBack" || ev.key === "GoBack") {
      ev.preventDefault();
      handleBack();
    } else if (code === 32 && S.player.open && S.player.meta && S.player.meta.type !== "live") {
      ev.preventDefault();
      var pb = $("pPlayBtn");
      if (pb) pb.click();
    }
  });

  /* ==================== INIT ==================== */
  pushNavGuard();
  loadLocalState();
  bootstrap(false);
})();
