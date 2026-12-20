const el = id => document.getElementById(id);
const canvas = el("game");
let database, scale = 1, saveTimer, startupTimer;
let failed = false;

// Distance from the centered base to the nearest visible HUD control. Measure only
// on layout changes. This includes browser safe areas and the optional install UI.
const hud = document.querySelectorAll("header > div, nav, .command, .desktop, .turn, .readout, .touch");
let fit = 1;
function measureArena() {
    const {width, height} = canvas.parentElement.getBoundingClientRect();
    const x = width / 2, y = height / 2;
    const radius = Math.min(x, y);
    let available = radius;
    for (const item of hud) {
        const box = item.getBoundingClientRect();
        if (!box.width || !box.height) continue;
        const dx = Math.max(0, box.left - x, x - box.right);
        const dy = Math.max(0, box.top - y, y - box.bottom);
        available = Math.min(available, Math.hypot(dx, dy) - 8);
    }
    fit = radius > 0 ? radius / Math.max(radius * 0.5, available) : 1;
}
const layout = new ResizeObserver(measureArena);
layout.observe(canvas.parentElement);
for (const item of hud) layout.observe(item);
window.perimeterFit = () => fit;

function fail(title, details) {
    if (failed) return;
    failed = true;
    clearTimeout(startupTimer);
    el("status").textContent = title;
    el("details").textContent = details;
    el("retry").hidden = false;
    el("loading").hidden = false;
}
el("retry").onclick = () => location.reload();

function storageError() {
    el("storage").textContent = " / Zoom not saved";
}

function readSettings() {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open("perimeter", 1);
        request.onupgradeneeded = () => request.result.createObjectStore("settings");
        request.onerror = request.onblocked = reject;
        request.onsuccess = () => {
            database = request.result;
            database.onversionchange = () => database.close();
            const read = database.transaction("settings").objectStore("settings").get("zoom");
            read.onerror = reject;
            read.onsuccess = () => {
                if (Number.isFinite(read.result) && read.result > 0) {
                    scale = read.result;
                }
                resolve();
            };
        };
    });
}

function saveSettings() {
    clearTimeout(saveTimer);
    saveTimer = undefined;
    if (!database) return;
    try {
        const tx = database.transaction("settings", "readwrite");
        tx.objectStore("settings").put(scale, "zoom");
        tx.onabort = storageError;
    } catch {
        storageError();
    }
}

document.addEventListener("visibilitychange", () => {
    if (document.hidden && saveTimer) saveSettings();
});

// The canvas owns drag and pinch. Each control owns its pointer until release,
// even when the thumb slides off the button. Rust handles acceleration and aiming.
let held = 0, pressed = 0;
const pads = [el("left"), el("right")];
pads.forEach((button, index) => {
    const bit = 1 << index;
    const release = () => {
        held &= ~bit;
        button.classList.remove("active");
    };
    button.onpointerdown = event => {
        if (event.button !== 0 || held & bit) return;
        event.preventDefault();
        canvas.focus({preventScroll: true});
        button.setPointerCapture(event.pointerId);
        button.classList.add("active");
        held |= bit;
        pressed |= bit << 3;
    };
    button.onlostpointercapture = release;
    button.oncontextmenu = event => event.preventDefault();
    button.onclick = event => {
        // Keyboard and assistive activation have no pointer press.
        if (event.detail === 0) {
            canvas.focus({preventScroll: true});
            pressed |= bit << 3;
        }
    };
});
function releasePads() {
    held = pressed = 0;
    for (const pad of pads) pad.classList.remove("active");
}
window.addEventListener("blur", releasePads);
window.addEventListener("resize", releasePads);
document.addEventListener("visibilitychange", releasePads);
el("reset").onclick = () => {
    canvas.focus({preventScroll: true});
    releasePads();
    pressed = 4;
};
window.perimeterControls = () => {
    const flags = held | pressed;
    pressed = 0;
    return flags;
};
const stress = new URLSearchParams(location.search).has("stress");
window.perimeterStress = () => stress;
el("metrics").hidden = !stress;
document.querySelector(".combat").hidden = stress;
window.perimeterMetrics = line => { el("metrics").textContent = line; };
el("action").onpointerdown = event => event.preventDefault();
el("action").onclick = () => {
    canvas.focus({preventScroll: true});
    releasePads();
    pressed = 32;
};
let lastAction, lastHp, lastKills;
window.perimeterHud = (state, action, hp, kills, progress, total) => {
    if (action !== lastAction) {
        lastAction = action;
        for (const control of [...pads, el("reset")]) {
            control.disabled = action !== "Start wave" && action !== "Pause";
        }
        el("phase").textContent = state;
        el("action").textContent = action;
        el("action").classList.toggle("live", action === "Pause");
        el("hint").textContent = action === "Start wave" ? "Keep drones in the yellow arc"
            : action === "Pause" ? "" : state;
    }
    if (stress || (lastHp === hp && lastKills === kills)) return;
    if (hp < lastHp) {
        el("damage").animate([{opacity:1}, {opacity:0}], 350);
    }
    lastHp = hp;
    lastKills = kills;
    el("hp").textContent = hp + "%";
    el("hp").classList.toggle("critical", hp <= 40);
    el("kills").textContent = String(kills).padStart(2, "0");
    el("progress").textContent = String(progress).padStart(2, "0") + " / " + total;
    el("fill").style.transform = "scaleX(" + progress / total + ")";
};
let lastBearing;

window.perimeterZoom = () => scale;
window.perimeterFrame = (angle, zoom) => {
    if (failed) return;
    if (lastBearing === undefined) {
        clearTimeout(startupTimer);
        el("loading").hidden = true;
    }
    const degrees = Math.round(angle) % 360;
    if (lastBearing !== degrees) {
        el("bearing").textContent = String(degrees).padStart(3, "0") + "°";
        lastBearing = degrees;
    }
    if (scale !== zoom) {
        scale = zoom;
        clearTimeout(saveTimer);
        saveTimer = setTimeout(saveSettings, 200);
    }
};

let promptEvent;
window.addEventListener("beforeinstallprompt", event => {
    event.preventDefault();
    promptEvent = event;
    el("install").hidden = false;
});
el("install").onclick = async () => {
    el("install").hidden = true;
    try {
        await promptEvent.prompt();
    } catch (error) {
        console.warn("Install prompt unavailable", error);
    } finally {
        promptEvent = undefined;
    }
};
if (document.fullscreenEnabled) {
    el("fullscreen").hidden = false;
    el("fullscreen").onclick = async () => {
        try {
            if (document.fullscreenElement) await document.exitFullscreen();
            else await document.documentElement.requestFullscreen();
        } catch (error) {
            console.warn("Fullscreen unavailable", error);
        }
    };
}

async function prepareOffline() {
    const label = el("cache");
    label.textContent = "Caching assets";
    try {
        const sw = navigator.serviceWorker;
        sw.addEventListener("message", event => {
            if (event.source === sw.controller && event.data?.type === "cache-status") {
                label.textContent = event.data.ready ? "Ready offline" : "Offline unavailable";
            }
        });
        const check = () => sw.controller?.postMessage("check-cache");
        sw.addEventListener("controllerchange", check);
        const registration = await sw.register("./sw.js", {updateViaCache: "none"});
        const installing = registration.installing;
        installing?.addEventListener("statechange", () => {
            if (installing.state === "redundant" && !sw.controller) label.textContent = "Offline unavailable";
        });
        await sw.ready;
        check();
    } catch (error) {
        console.warn("Offline setup", error);
        label.textContent = "Offline unavailable";
    }
}

async function start() {
    if (!isSecureContext) return fail("Secure connection required", "Open Perimeter over HTTPS or localhost.");
    if (!navigator.gpu || !await navigator.gpu.requestAdapter()) {
        return fail("WebGPU required", "Use a browser and device with WebGPU and hardware acceleration enabled.");
    }
    el("status").textContent = "Starting Blacksite";
    startupTimer = setTimeout(() => fail("Startup timed out", "Check connectivity and WebGPU support, then retry."), 90000);
    await readSettings().catch(storageError);
    const {default: init} = await import("./perimeter.js");
    await init();
    canvas.focus();
    prepareOffline();
}
function startupError(error) {
    console.error(error);
    fail("Could not start Perimeter", navigator.onLine
        ? "Check WebGPU support and reload the game."
        : "Reconnect to finish downloading the offline files.");
}
window.addEventListener("unhandledrejection", event => startupError(event.reason));
window.addEventListener("error", event => startupError(event.error));
start().catch(startupError);
