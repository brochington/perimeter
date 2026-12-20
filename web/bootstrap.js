const el = id => document.getElementById(id);
const canvas = el("game");
let database, scale = 1, saveTimer, startupTimer;
let failed = false;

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
                if (Number.isFinite(read.result) && read.result >= 0.6 && read.result <= 1.45) {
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

// Bindings called by the Bevy view. Keep gameplay and gesture handling in Rust.
window.perimeterZoom = () => scale;
window.perimeterFrame = (angle, zoom) => {
    if (failed) return;
    clearTimeout(startupTimer);
    el("loading").hidden = true;
    el("bearing").textContent = String(Math.round(angle) % 360).padStart(3, "0") + "°";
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
