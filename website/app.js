(function () {
  "use strict";

  var REPO = "Keith-Poncardas/plokplok";
  var ALLOWED_URL_PREFIX = "https://github.com/" + REPO + "/";
  var RELEASES_PAGE_URL = ALLOWED_URL_PREFIX + "releases";
  var LATEST_API_URL = "https://api.github.com/repos/" + REPO + "/releases/latest";
  var CACHE_KEY = "plokplok-latest-release-v1";
  var CACHE_TTL_MS = 10 * 60 * 1000;
  var FETCH_TIMEOUT_MS = 6000;
  var FALLBACK_VERSION = "0.1.0";

  var SKIN_LABELS = {
    classic_dark: "Classic Dark",
    light_edition: "Light Edition",
    midnight_oled: "Midnight OLED Minimal",
    warm_paper: "Warm Paper",
    retro_amber: "Retro Amber Digital",
    swiss_analog: "Swiss Analog"
  };

  var FLIP_SKINS = {
    classic_dark: true,
    light_edition: true,
    warm_paper: true
  };

  var SEVEN_SEG_MAP = {
    "0": [1, 1, 1, 1, 1, 1, 0],
    "1": [0, 1, 1, 0, 0, 0, 0],
    "2": [1, 1, 0, 1, 1, 0, 1],
    "3": [1, 1, 1, 1, 0, 0, 1],
    "4": [0, 1, 1, 0, 0, 1, 1],
    "5": [1, 0, 1, 1, 0, 1, 1],
    "6": [1, 0, 1, 1, 1, 1, 1],
    "7": [1, 1, 1, 0, 0, 0, 0],
    "8": [1, 1, 1, 1, 1, 1, 1],
    "9": [1, 1, 1, 1, 0, 1, 1]
  };

  var SEVEN_SEG_POLYGONS = [
    "12,6 52,6 46,14 18,14",
    "54,8 59,13 56,48 49,43 51,16",
    "55,56 58,91 52,96 47,89 49,61",
    "18,90 46,90 50,98 12,98",
    "9,56 15,61 13,89 7,96 6,91",
    "11,8 17,16 15,43 8,48 6,13",
    "14,48 50,48 54,52 50,56 14,56 10,52"
  ];

  var SVG_NS = "http://www.w3.org/2000/svg";

  function canonicalArtifacts(version) {
    return {
      windowsExe: "PlokPlok-" + version + "-windows-x64-setup.exe",
      macosDmg: "PlokPlok-" + version + "-macos-universal.dmg",
      macosPkg: "PlokPlok-" + version + "-macos-universal.pkg",
      linuxAppImage: "PlokPlok-" + version + "-linux-x86_64.AppImage",
      linuxDeb: "plokplok_" + version + "_amd64.deb",
      checksums: "SHA256SUMS.txt"
    };
  }

  function isTrustedGithubUrl(url) {
    return typeof url === "string" && url.indexOf(ALLOWED_URL_PREFIX) === 0;
  }

  function fallbackDownloadUrl(filename) {
    return RELEASES_PAGE_URL + "/latest/download/" + filename;
  }

  function pad2(n) {
    return n < 10 ? "0" + n : String(n);
  }

  function prefersReducedMotion() {
    return !!(window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches);
  }

  /* ------------------------------------------------------------------------
     OS Auto-Detection
     ------------------------------------------------------------------------ */
  function detectPlatform() {
    var uaDataPlatform =
      navigator.userAgentData && typeof navigator.userAgentData.platform === "string"
        ? navigator.userAgentData.platform
        : "";
    var raw = (uaDataPlatform + " " + (navigator.platform || "") + " " + (navigator.userAgent || "")).toLowerCase();

    if (/iphone|ipad|ipod|android|mobile/.test(raw)) {
      return "other";
    }
    if (raw.indexOf("win") !== -1) {
      return "windows";
    }
    if (raw.indexOf("mac") !== -1 || raw.indexOf("darwin") !== -1) {
      return "macos";
    }
    if (raw.indexOf("linux") !== -1 || raw.indexOf("x11") !== -1) {
      return "linux";
    }
    return "other";
  }

  var state = {
    os: detectPlatform(),
    skin: "classic_dark",
    is24h: false,
    showSeconds: true,
    showDate: false,
    release: {
      version: FALLBACK_VERSION,
      tag: "v" + FALLBACK_VERSION,
      publishedAt: null,
      releaseUrl: RELEASES_PAGE_URL,
      artifacts: canonicalArtifacts(FALLBACK_VERSION),
      urls: null,
      source: "fallback"
    },
    prevShowcase: { hours: null, minutes: null, seconds: null },
    prevHero: { hours: null, minutes: null },
    tickTimer: null
  };

  /* ------------------------------------------------------------------------
     Theme & Mobile Menu Controls
     ------------------------------------------------------------------------ */
  function initThemeToggle() {
    var btn = document.getElementById("theme-toggle");
    if (!btn) {
      return;
    }

    function syncButton() {
      var isLight = document.documentElement.getAttribute("data-theme") === "light";
      btn.setAttribute("aria-pressed", String(isLight));
      btn.setAttribute("aria-label", isLight ? "Switch to Dark theme" : "Switch to Light theme");
      var metaTheme = document.querySelector('meta[name="theme-color"]');
      if (metaTheme) {
        metaTheme.setAttribute("content", isLight ? "#FAFAFA" : "#09090B");
      }
    }

    syncButton();

    btn.addEventListener("click", function () {
      var current = document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark";
      var next = current === "light" ? "dark" : "light";
      document.documentElement.setAttribute("data-theme", next);
      try {
        localStorage.setItem("plokplok-theme", next);
      } catch (_e) {
        /* Ignore storage restrictions */
      }
      syncButton();
    });
  }

  function initMobileMenu() {
    var btn = document.getElementById("mobile-menu-btn");
    var nav = document.getElementById("mobile-nav");
    if (!btn || !nav) {
      return;
    }

    function closeMenu() {
      nav.hidden = true;
      btn.setAttribute("aria-expanded", "false");
      btn.setAttribute("aria-label", "Open navigation menu");
    }

    btn.addEventListener("click", function () {
      var willOpen = nav.hidden;
      nav.hidden = !willOpen;
      btn.setAttribute("aria-expanded", String(willOpen));
      btn.setAttribute("aria-label", willOpen ? "Close navigation menu" : "Open navigation menu");
    });

    nav.addEventListener("click", function (ev) {
      if (ev.target && ev.target.tagName === "A") {
        closeMenu();
      }
    });

    document.addEventListener("keydown", function (ev) {
      if (ev.key === "Escape" && !nav.hidden) {
        closeMenu();
        btn.focus();
      }
    });
  }

  /* ------------------------------------------------------------------------
     Release Metadata Rendering & GitHub Releases Live Sync
     ------------------------------------------------------------------------ */
  function resolveArtifactUrl(key) {
    var rel = state.release;
    if (rel.urls && isTrustedGithubUrl(rel.urls[key])) {
      return rel.urls[key];
    }
    var filename = rel.artifacts[key];
    return fallbackDownloadUrl(filename);
  }

  function applyReleaseToDom() {
    var rel = state.release;
    var versionText = "Latest Stable · v" + rel.version;

    var labels = document.querySelectorAll("[data-release-label]");
    for (var i = 0; i < labels.length; i++) {
      labels[i].textContent = versionText;
    }

    var notesLink = document.getElementById("release-notes-link");
    if (notesLink && isTrustedGithubUrl(rel.releaseUrl)) {
      notesLink.setAttribute("href", rel.releaseUrl);
    }

    var syncNote = document.getElementById("release-sync-note");
    if (syncNote) {
      if (rel.source === "live" && rel.publishedAt) {
        var dt = new Date(rel.publishedAt);
        var formatted = !isNaN(dt.getTime())
          ? dt.toLocaleDateString(undefined, { year: "numeric", month: "short", day: "numeric" })
          : "";
        syncNote.textContent = formatted
          ? "Published " + formatted + " via GitHub Releases"
          : "Live release synced from GitHub Releases";
      } else {
        syncNote.textContent = "Showing v" + rel.version + " · View all releases on GitHub";
      }
    }

    var keys = Object.keys(rel.artifacts);
    for (var k = 0; k < keys.length; k++) {
      var key = keys[k];
      var url = resolveArtifactUrl(key);
      var filename = rel.artifacts[key];

      var links = document.querySelectorAll('[data-artifact="' + key + '"]');
      for (var l = 0; l < links.length; l++) {
        links[l].setAttribute("href", url);
      }

      var names = document.querySelectorAll('[data-artifact-name="' + key + '"]');
      for (var n = 0; n < names.length; n++) {
        names[n].textContent = filename;
      }
    }

    applyOsToHeroAndCards();
  }

  function applyOsToHeroAndCards() {
    var heroBtn = document.getElementById("hero-download-btn");
    var heroLabel = document.getElementById("hero-download-label");
    var heroCaption = document.getElementById("hero-os-caption");

    if (heroBtn && heroLabel && heroCaption) {
      if (state.os === "windows") {
        heroBtn.setAttribute("href", resolveArtifactUrl("windowsExe"));
        heroLabel.textContent = "Download for Windows";
        heroCaption.textContent = "Windows 10 & 11 · Quick per-user installer";
      } else if (state.os === "macos") {
        heroBtn.setAttribute("href", resolveArtifactUrl("macosDmg"));
        heroLabel.textContent = "Download for macOS";
        heroCaption.textContent = "macOS 11+ · Apple Silicon & Intel Universal";
      } else if (state.os === "linux") {
        heroBtn.setAttribute("href", resolveArtifactUrl("linuxAppImage"));
        heroLabel.textContent = "Download for Linux";
        heroCaption.textContent = "Universal AppImage · Debian/Ubuntu .deb also available";
      } else {
        heroBtn.setAttribute("href", "#download");
        heroLabel.textContent = "Choose Your Platform";
        heroCaption.textContent = "Available for Windows, macOS, and Linux";
      }
    }

    var cards = document.querySelectorAll("[data-os-card]");
    for (var i = 0; i < cards.length; i++) {
      var osName = cards[i].getAttribute("data-os-card");
      cards[i].classList.toggle("is-recommended", osName === state.os);
    }
  }

  function parseGithubReleasePayload(data) {
    if (!data || typeof data !== "object" || data.prerelease === true || data.draft === true) {
      return null;
    }
    var tag = typeof data.tag_name === "string" ? data.tag_name.trim() : "";
    if (!/^v\d+\.\d+\.\d+$/.test(tag)) {
      return null;
    }
    var version = tag.slice(1);
    var artifacts = canonicalArtifacts(version);
    var urls = {};
    var assets = Array.isArray(data.assets) ? data.assets : [];

    var keys = Object.keys(artifacts);
    for (var i = 0; i < keys.length; i++) {
      var key = keys[i];
      var targetName = artifacts[key];
      var matchedUrl = null;
      for (var j = 0; j < assets.length; j++) {
        var asset = assets[j];
        if (asset && asset.name === targetName && isTrustedGithubUrl(asset.browser_download_url)) {
          matchedUrl = asset.browser_download_url;
          break;
        }
      }
      urls[key] = matchedUrl || fallbackDownloadUrl(targetName);
    }

    return {
      version: version,
      tag: tag,
      publishedAt: typeof data.published_at === "string" ? data.published_at : null,
      releaseUrl: isTrustedGithubUrl(data.html_url) ? data.html_url : RELEASES_PAGE_URL,
      artifacts: artifacts,
      urls: urls,
      source: "live"
    };
  }

  function loadBakedReleaseMeta() {
    if (typeof fetch !== "function" || window.location.protocol === "file:") {
      return Promise.resolve();
    }
    return fetch("release-meta.json", { cache: "no-cache" })
      .then(function (res) {
        return res.ok ? res.json() : null;
      })
      .then(function (meta) {
        if (!meta || typeof meta.version !== "string" || !/^\d+\.\d+\.\d+$/.test(meta.version)) {
          return;
        }
        state.release.version = meta.version;
        state.release.tag = "v" + meta.version;
        state.release.publishedAt = typeof meta.publishedAt === "string" ? meta.publishedAt : null;
        if (isTrustedGithubUrl(meta.releaseUrl)) {
          state.release.releaseUrl = meta.releaseUrl;
        }
        state.release.artifacts = canonicalArtifacts(meta.version);
        applyReleaseToDom();
      })
      .catch(function () {
        /* Baked inline fallback remains active */
      });
  }

  function syncLatestGithubRelease() {
    if (typeof fetch !== "function") {
      return;
    }

    try {
      var cachedRaw = sessionStorage.getItem(CACHE_KEY);
      if (cachedRaw) {
        var cached = JSON.parse(cachedRaw);
        if (cached && cached.ts && Date.now() - cached.ts < CACHE_TTL_MS && cached.release) {
          state.release = cached.release;
          applyReleaseToDom();
          return;
        }
      }
    } catch (_e) {
      /* Ignore storage errors */
    }

    var controller = typeof AbortController === "function" ? new AbortController() : null;
    var timeoutId = controller
      ? window.setTimeout(function () {
          controller.abort();
        }, FETCH_TIMEOUT_MS)
      : null;

    var opts = {
      headers: { Accept: "application/vnd.github+json" }
    };
    if (controller) {
      opts.signal = controller.signal;
    }

    fetch(LATEST_API_URL, opts)
      .then(function (res) {
        if (!res.ok) {
          return null;
        }
        return res.json();
      })
      .then(function (payload) {
        var parsed = parseGithubReleasePayload(payload);
        if (!parsed) {
          return;
        }
        state.release = parsed;
        applyReleaseToDom();
        try {
          sessionStorage.setItem(CACHE_KEY, JSON.stringify({ ts: Date.now(), release: parsed }));
        } catch (_e) {
          /* Ignore storage quota errors */
        }
      })
      .catch(function () {
        /* Graceful offline / rate-limit / 404 fallback */
      })
      .finally(function () {
        if (timeoutId !== null) {
          window.clearTimeout(timeoutId);
        }
      });
  }

  /* ------------------------------------------------------------------------
     Vector Clock Helpers (Retro Amber 7-Segment & Swiss Analog Dial)
     ------------------------------------------------------------------------ */
  function initSwissDialTicks() {
    var group = document.getElementById("swiss-ticks");
    if (!group || group.childNodes.length > 0) {
      return;
    }

    for (var i = 0; i < 60; i++) {
      var isHour = i % 5 === 0;
      var line = document.createElementNS(SVG_NS, "line");
      line.setAttribute("x1", "120");
      line.setAttribute("x2", "120");
      line.setAttribute("y1", isHour ? "16" : "18");
      line.setAttribute("y2", isHour ? "34" : "25");
      line.setAttribute("stroke", isHour ? "#F4F4F5" : "#2C2C32");
      line.setAttribute("stroke-width", isHour ? "3.6" : "1.6");
      line.setAttribute("stroke-linecap", "round");
      line.setAttribute("transform", "rotate(" + i * 6 + " 120 120)");
      group.appendChild(line);
    }
  }

  function renderRetroAmberSvg(chars, showColon) {
    var svg = document.getElementById("retro-svg");
    if (!svg) {
      return;
    }

    var digitW = 64;
    var gap = 10;
    var colonW = 24;
    var totalW = 0;
    for (var c = 0; c < chars.length; c++) {
      totalW += chars[c] === ":" ? colonW : digitW;
      if (c < chars.length - 1) {
        totalW += gap;
      }
    }

    svg.setAttribute("viewBox", "0 0 " + totalW + " 104");
    while (svg.firstChild) {
      svg.removeChild(svg.firstChild);
    }

    var cursorX = 0;
    for (var i = 0; i < chars.length; i++) {
      var ch = chars[i];
      if (ch === ":") {
        var dotTop = document.createElementNS(SVG_NS, "circle");
        dotTop.setAttribute("cx", String(cursorX + colonW / 2));
        dotTop.setAttribute("cy", "34");
        dotTop.setAttribute("r", "4.8");
        dotTop.setAttribute("class", showColon ? "retro-seg-on" : "retro-seg-ghost");
        svg.appendChild(dotTop);

        var dotBottom = document.createElementNS(SVG_NS, "circle");
        dotBottom.setAttribute("cx", String(cursorX + colonW / 2));
        dotBottom.setAttribute("cy", "70");
        dotBottom.setAttribute("r", "4.8");
        dotBottom.setAttribute("class", showColon ? "retro-seg-on" : "retro-seg-ghost");
        svg.appendChild(dotBottom);

        cursorX += colonW + gap;
        continue;
      }

      var mask = SEVEN_SEG_MAP[ch] || SEVEN_SEG_MAP["0"];
      var g = document.createElementNS(SVG_NS, "g");
      g.setAttribute("transform", "translate(" + cursorX + " 0)");

      for (var s = 0; s < 7; s++) {
        var poly = document.createElementNS(SVG_NS, "polygon");
        poly.setAttribute("points", SEVEN_SEG_POLYGONS[s]);
        poly.setAttribute("class", mask[s] ? "retro-seg-on" : "retro-seg-ghost");
        g.appendChild(poly);
      }

      svg.appendChild(g);
      cursorX += digitW + gap;
    }
  }

  /* ------------------------------------------------------------------------
     Split-Flap Tile Updater (Zero-Flash 2.5D Flip)
     ------------------------------------------------------------------------ */
  function setTileImmediate(tile, value) {
    if (!tile) {
      return;
    }
    tile.classList.remove("is-flipping");
    var topVal = tile.querySelector("[data-val-top]");
    var botVal = tile.querySelector("[data-val-bottom]");
    var flapTop = tile.querySelector("[data-flap-top]");
    var flapBot = tile.querySelector("[data-flap-bottom]");
    if (topVal) topVal.textContent = value;
    if (botVal) botVal.textContent = value;
    if (flapTop) flapTop.textContent = value;
    if (flapBot) flapBot.textContent = value;
  }

  function updateFlipTile(tile, prevVal, nextVal) {
    if (!tile) {
      return;
    }
    if (prevVal === null || prevVal === nextVal || prefersReducedMotion()) {
      setTileImmediate(tile, nextVal);
      return;
    }

    var topVal = tile.querySelector("[data-val-top]");
    var botVal = tile.querySelector("[data-val-bottom]");
    var flapTop = tile.querySelector("[data-flap-top]");
    var flapBot = tile.querySelector("[data-flap-bottom]");

    tile.classList.remove("is-flipping");
    if (topVal) topVal.textContent = nextVal;
    if (botVal) botVal.textContent = prevVal;
    if (flapTop) flapTop.textContent = prevVal;
    if (flapBot) flapBot.textContent = nextVal;

    void tile.offsetWidth;
    tile.classList.add("is-flipping");

    if (tile._flipTimeout) {
      window.clearTimeout(tile._flipTimeout);
    }
    tile._flipTimeout = window.setTimeout(function () {
      if (botVal) botVal.textContent = nextVal;
      tile.classList.remove("is-flipping");
      tile._flipTimeout = null;
    }, 290);
  }

  /* ------------------------------------------------------------------------
     Live Clock Tick & Showcase State
     ------------------------------------------------------------------------ */
  function formatClockSnapshot(now) {
    var h24 = now.getHours();
    var period = h24 >= 12 ? "PM" : "AM";
    var hDisplay = state.is24h ? h24 : h24 % 12 || 12;
    var hours = pad2(hDisplay);
    var minutes = pad2(now.getMinutes());
    var seconds = pad2(now.getSeconds());
    var dateText = now.toLocaleDateString(undefined, {
      weekday: "short",
      month: "short",
      day: "numeric"
    });
    return {
      h24: h24,
      m: now.getMinutes(),
      s: now.getSeconds(),
      dayNum: String(now.getDate()),
      hours: hours,
      minutes: minutes,
      seconds: seconds,
      period: period,
      dateText: dateText
    };
  }

  function renderAllClocks(forceImmediate) {
    var snap = formatClockSnapshot(new Date());

    // 1. Hero mini preview (tracks active flip/time format gently in Classic Dark)
    var heroStage = document.getElementById("hero-clock-stage");
    if (heroStage) {
      var heroHourTile = heroStage.querySelector('[data-hero-tile="hours"]');
      var heroMinTile = heroStage.querySelector('[data-hero-tile="minutes"]');
      var heroPeriod = heroStage.querySelector("[data-hero-period]");
      if (heroPeriod) {
        heroPeriod.textContent = snap.period;
        heroPeriod.hidden = state.is24h;
      }
      updateFlipTile(heroHourTile, forceImmediate ? null : state.prevHero.hours, snap.hours);
      updateFlipTile(heroMinTile, forceImmediate ? null : state.prevHero.minutes, snap.minutes);
      state.prevHero.hours = snap.hours;
      state.prevHero.minutes = snap.minutes;
    }

    // 2. Main Interactive Showcase
    var stage = document.getElementById("showcase-stage");
    if (!stage) {
      return;
    }
    stage.setAttribute("data-skin", state.skin);
    stage.setAttribute("data-seconds", String(state.showSeconds));

    var dateNodes = stage.querySelectorAll("[data-clock-date]");
    for (var d = 0; d < dateNodes.length; d++) {
      dateNodes[d].textContent = snap.dateText;
      dateNodes[d].hidden = !state.showDate;
    }

    if (FLIP_SKINS[state.skin]) {
      var hourTile = stage.querySelector('[data-tile="hours"]');
      var minTile = stage.querySelector('[data-tile="minutes"]');
      var secTile = stage.querySelector('[data-tile="seconds"]');
      var periodEl = document.getElementById("flip-period");

      if (periodEl) {
        periodEl.textContent = snap.period;
        periodEl.hidden = state.is24h;
      }
      if (secTile) {
        secTile.hidden = !state.showSeconds;
      }

      updateFlipTile(hourTile, forceImmediate ? null : state.prevShowcase.hours, snap.hours);
      updateFlipTile(minTile, forceImmediate ? null : state.prevShowcase.minutes, snap.minutes);
      if (state.showSeconds) {
        updateFlipTile(secTile, forceImmediate ? null : state.prevShowcase.seconds, snap.seconds);
      }
    } else if (state.skin === "midnight_oled") {
      var oledDigits = document.getElementById("oled-digits");
      var oledPeriod = document.getElementById("oled-period");
      if (oledDigits) {
        oledDigits.textContent = state.showSeconds
          ? snap.hours + ":" + snap.minutes + ":" + snap.seconds
          : snap.hours + ":" + snap.minutes;
      }
      if (oledPeriod) {
        oledPeriod.textContent = snap.period;
        oledPeriod.hidden = state.is24h;
      }
    } else if (state.skin === "retro_amber") {
      var retroPeriod = document.getElementById("retro-period");
      if (retroPeriod) {
        retroPeriod.textContent = snap.period;
        retroPeriod.hidden = state.is24h;
      }
      var chars = state.showSeconds
        ? (snap.hours + ":" + snap.minutes + ":" + snap.seconds).split("")
        : (snap.hours + ":" + snap.minutes).split("");
      renderRetroAmberSvg(chars, true);
    } else if (state.skin === "swiss_analog") {
      var secDeg = snap.s * 6;
      var minDeg = snap.m * 6 + snap.s * 0.1;
      var hourDeg = (snap.h24 % 12) * 30 + snap.m * 0.5;
      var hourHand = document.getElementById("swiss-hand-hour");
      var minHand = document.getElementById("swiss-hand-minute");
      var secHand = document.getElementById("swiss-hand-second");
      var dateBox = document.getElementById("swiss-date-box");
      var dateDay = document.getElementById("swiss-date-day");

      if (hourHand) hourHand.setAttribute("transform", "rotate(" + hourDeg.toFixed(2) + " 120 120)");
      if (minHand) minHand.setAttribute("transform", "rotate(" + minDeg.toFixed(2) + " 120 120)");
      if (secHand) {
        secHand.setAttribute("transform", "rotate(" + secDeg.toFixed(2) + " 120 120)");
        secHand.style.display = state.showSeconds ? "" : "none";
      }
      if (dateBox) {
        if (state.showDate) {
          dateBox.removeAttribute("hidden");
        } else {
          dateBox.setAttribute("hidden", "");
        }
      }
      if (dateDay) {
        dateDay.textContent = snap.dayNum;
      }
    }

    state.prevShowcase.hours = snap.hours;
    state.prevShowcase.minutes = snap.minutes;
    state.prevShowcase.seconds = snap.seconds;
  }

  function scheduleNextTick() {
    if (state.tickTimer !== null) {
      window.clearTimeout(state.tickTimer);
      state.tickTimer = null;
    }
    if (document.hidden) {
      return;
    }
    var delay = 1000 - (Date.now() % 1000) + 12;
    state.tickTimer = window.setTimeout(function () {
      renderAllClocks(false);
      scheduleNextTick();
    }, delay);
  }

  function setActiveSkin(skinId) {
    if (!SKIN_LABELS[skinId]) {
      return;
    }
    state.skin = skinId;
    state.prevShowcase = { hours: null, minutes: null, seconds: null };

    var viewFlip = document.getElementById("view-flip");
    var viewOled = document.getElementById("view-oled");
    var viewRetro = document.getElementById("view-retro");
    var viewSwiss = document.getElementById("view-swiss");

    if (viewFlip) viewFlip.hidden = !FLIP_SKINS[skinId];
    if (viewOled) viewOled.hidden = skinId !== "midnight_oled";
    if (viewRetro) viewRetro.hidden = skinId !== "retro_amber";
    if (viewSwiss) viewSwiss.hidden = skinId !== "swiss_analog";

    var options = document.querySelectorAll("[data-skin-option]");
    for (var i = 0; i < options.length; i++) {
      var isSelected = options[i].getAttribute("data-skin-option") === skinId;
      options[i].setAttribute("aria-checked", String(isSelected));
      options[i].setAttribute("tabindex", isSelected ? "0" : "-1");
    }

    var heroStageLabel = document.getElementById("hero-active-skin-label");
    if (heroStageLabel) {
      heroStageLabel.textContent = SKIN_LABELS[skinId] + " · Live Preview";
    }

    renderAllClocks(true);
  }

  function initShowcaseControls() {
    var picker = document.getElementById("skin-picker");
    if (picker) {
      var cards = Array.prototype.slice.call(picker.querySelectorAll("[data-skin-option]"));
      cards.forEach(function (card, idx) {
        card.addEventListener("click", function () {
          setActiveSkin(card.getAttribute("data-skin-option"));
        });
        card.addEventListener("keydown", function (ev) {
          var nextIdx = null;
          if (ev.key === "ArrowRight" || ev.key === "ArrowDown") {
            nextIdx = (idx + 1) % cards.length;
          } else if (ev.key === "ArrowLeft" || ev.key === "ArrowUp") {
            nextIdx = (idx - 1 + cards.length) % cards.length;
          } else if (ev.key === "Home") {
            nextIdx = 0;
          } else if (ev.key === "End") {
            nextIdx = cards.length - 1;
          }
          if (nextIdx !== null) {
            ev.preventDefault();
            var target = cards[nextIdx];
            setActiveSkin(target.getAttribute("data-skin-option"));
            target.focus();
          }
        });
      });
    }

    var fmt12 = document.getElementById("fmt-12h");
    var fmt24 = document.getElementById("fmt-24h");
    function setFormat(is24h) {
      state.is24h = is24h;
      if (fmt12) fmt12.setAttribute("aria-pressed", String(!is24h));
      if (fmt24) fmt24.setAttribute("aria-pressed", String(is24h));
      renderAllClocks(true);
    }
    if (fmt12) fmt12.addEventListener("click", function () { setFormat(false); });
    if (fmt24) fmt24.addEventListener("click", function () { setFormat(true); });

    var secBtn = document.getElementById("toggle-seconds");
    if (secBtn) {
      secBtn.addEventListener("click", function () {
        state.showSeconds = !state.showSeconds;
        secBtn.setAttribute("aria-pressed", String(state.showSeconds));
        renderAllClocks(true);
      });
    }

    var dateBtn = document.getElementById("toggle-date");
    if (dateBtn) {
      dateBtn.addEventListener("click", function () {
        state.showDate = !state.showDate;
        dateBtn.setAttribute("aria-pressed", String(state.showDate));
        renderAllClocks(true);
      });
    }

    // Fullscreen preview (native Fullscreen API with fixed-overlay fallback)
    var stageWrap = document.getElementById("stage-wrap");
    var fsBtn = document.getElementById("fullscreen-btn");
    var exitBtn = document.getElementById("fullscreen-exit-btn");

    function exitFullscreenPreview() {
      if (document.fullscreenElement && document.exitFullscreen) {
        document.exitFullscreen().catch(function () {});
      }
      if (stageWrap) {
        stageWrap.classList.remove("is-fullscreen-overlay");
      }
      document.body.style.overflow = "";
    }

    if (fsBtn && stageWrap) {
      fsBtn.addEventListener("click", function () {
        if (stageWrap.requestFullscreen) {
          stageWrap.requestFullscreen().catch(function () {
            stageWrap.classList.add("is-fullscreen-overlay");
            document.body.style.overflow = "hidden";
          });
        } else {
          stageWrap.classList.add("is-fullscreen-overlay");
          document.body.style.overflow = "hidden";
        }
      });
    }

    if (exitBtn) {
      exitBtn.addEventListener("click", exitFullscreenPreview);
    }

    document.addEventListener("keydown", function (ev) {
      if (ev.key === "Escape" && stageWrap && stageWrap.classList.contains("is-fullscreen-overlay")) {
        exitFullscreenPreview();
      }
    });

    document.addEventListener("visibilitychange", function () {
      if (!document.hidden) {
        renderAllClocks(true);
        scheduleNextTick();
      } else if (state.tickTimer !== null) {
        window.clearTimeout(state.tickTimer);
        state.tickTimer = null;
      }
    });
  }

  /* ------------------------------------------------------------------------
     Install Guide Tabs & Copy Checksum Helper
     ------------------------------------------------------------------------ */
  function initInstallTabs() {
    var tabs = Array.prototype.slice.call(document.querySelectorAll("[data-os-tab]"));
    if (tabs.length === 0) {
      return;
    }

    function selectTab(osId) {
      var targetOs = osId === "macos" || osId === "linux" ? osId : "windows";
      tabs.forEach(function (tab) {
        var isSelected = tab.getAttribute("data-os-tab") === targetOs;
        tab.setAttribute("aria-selected", String(isSelected));
        tab.setAttribute("tabindex", isSelected ? "0" : "-1");
        var panelId = tab.getAttribute("aria-controls");
        var panel = panelId ? document.getElementById(panelId) : null;
        if (panel) {
          panel.hidden = !isSelected;
        }
      });
    }

    tabs.forEach(function (tab, idx) {
      tab.addEventListener("click", function () {
        selectTab(tab.getAttribute("data-os-tab"));
      });
      tab.addEventListener("keydown", function (ev) {
        var nextIdx = null;
        if (ev.key === "ArrowRight") {
          nextIdx = (idx + 1) % tabs.length;
        } else if (ev.key === "ArrowLeft") {
          nextIdx = (idx - 1 + tabs.length) % tabs.length;
        }
        if (nextIdx !== null) {
          ev.preventDefault();
          var nextTab = tabs[nextIdx];
          selectTab(nextTab.getAttribute("data-os-tab"));
          nextTab.focus();
        }
      });
    });

    selectTab(state.os);
  }

  function initCopyChecksum() {
    var btn = document.getElementById("copy-checksum-btn");
    var cmd = document.getElementById("checksum-command");
    if (!btn || !cmd) {
      return;
    }

    var resetTimer = null;
    btn.addEventListener("click", function () {
      var text = cmd.textContent || "";
      if (!navigator.clipboard || !navigator.clipboard.writeText) {
        return;
      }
      navigator.clipboard.writeText(text).then(function () {
        btn.textContent = "Copied!";
        if (resetTimer !== null) {
          window.clearTimeout(resetTimer);
        }
        resetTimer = window.setTimeout(function () {
          btn.textContent = "Copy Command";
        }, 2000);
      }).catch(function () {
        /* Ignore clipboard permission errors */
      });
    });
  }

  /* ------------------------------------------------------------------------
     Bootstrap
     ------------------------------------------------------------------------ */
  function bootstrap() {
    initThemeToggle();
    initMobileMenu();
    initSwissDialTicks();
    initShowcaseControls();
    initInstallTabs();
    initCopyChecksum();
    applyReleaseToDom();
    setActiveSkin("classic_dark");
    scheduleNextTick();
    loadBakedReleaseMeta().then(syncLatestGithubRelease);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", bootstrap);
  } else {
    bootstrap();
  }
})();
