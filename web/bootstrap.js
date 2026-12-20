const el = id => document.getElementById(id);
const canvas = el("game");
let database, scale = 1, saveTimer, startupTimer;
let failed = false;

// Distance from the centered base to the nearest visible HUD control. Measure only
// on layout changes. This includes browser safe areas and the optional install UI.
const hud = document.querySelectorAll("header > div, nav, .command, .desktop, .turn, .readout, .touch");
let fit = 1, origin = 0.5;
function measureArena() {
    const {width, height} = canvas.parentElement.getBoundingClientRect();
    origin = 0.5;
    if (!el("workshop").hidden && width <= 640 && height >= width) {
        const top = document.querySelector(".work-head").getBoundingClientRect().bottom;
        const bottom = el("catalog").getBoundingClientRect().top;
        origin = 1 - (top + bottom) / (2 * height);
        fit = Math.max(1, width / Math.max(1, bottom - top - 12));
        return;
    }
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
layout.observe(el("catalog"));
window.perimeterOrigin = () => origin;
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
let edit = 0;
window.perimeterEdit = () => {
    const command = edit;
    edit = 0;
    return command;
};
const parts = [
    ["Beam",10,60,"M9 16H43"],
    ["Long beam",16,80,"M3 16H49"],
    ["Elbow",10,60,"M9 16H26V3"],
    ["T-joint",15,75,"M9 16H26V3M26 16H43"],
    ["Cross",20,90,"M9 16H43M26 3V29"],
    ["Reinforced",30,180,"M9 12H43M9 20H43"],
    ["Armor",30,150,"M8 10H44L39 21H13Z"],
    ["Gun",60,60,"M8 11H29V21H8ZM29 16H46"],
];
const cards = parts.map(([name,cost,,path],index) => {
    const card = document.createElement("button");
    card.dataset.edit = index+1;
    card.innerHTML = `<svg viewBox="0 0 52 32" fill="none" stroke-linejoin="round" aria-hidden="true">
        <path d="${path}" stroke="#090b0c" stroke-width="11"/>
        <path d="${path}" stroke="currentColor" stroke-width="7"/>
        <path d="${path}" stroke="#292c2e" stroke-width="3"/>
        </svg><span>${name}</span><small>${cost} CR</small>`;
    el("catalog").append(card);
    return card;
});
for (const button of document.querySelectorAll("[data-edit]")) {
    button.onpointerdown = event => event.preventDefault();
    button.onclick = () => {
        canvas.focus({preventScroll:true});
        releasePads();
        edit = Number(button.dataset.edit);
    };
}
window.perimeterWorkshop = (open,index,credits,installed,salvage,hint,flags) => {
    if (el("workshop").hidden === open) {
        el("workshop").hidden = !open;
        requestAnimationFrame(measureArena);
    }
    document.body.classList.toggle("building",open);
    el("field").hidden = !installed && !salvage;
    el("count").textContent = installed;
    el("scrap").textContent = salvage;
    if (!open) return;
    const removing = Boolean(flags & 8);
    const [name,cost,hp] = parts[index];
    el("credits").textContent = credits;
    el("part").textContent = removing ? "Remove" : name;
    el("health").textContent = removing ? "" : hp + " HP";
    el("mount").textContent = hint;
    el("mount").classList.toggle("error",!(flags & 1));
    el("place").textContent = removing ? "Confirm" : "Install · " + cost;
    el("place").disabled = !(flags & 1);
    el("undo").disabled = !(flags & 2);
    el("redo").disabled = !(flags & 4);
    el("rotate").disabled = removing || ![2,3,7].includes(index);
    el("remove").setAttribute("aria-pressed",removing);
    cards.forEach((button,i) => button.setAttribute("aria-pressed",i === index && !removing));
};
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
        el("build").hidden = stress || action === "Pause" || action === "Resume";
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
