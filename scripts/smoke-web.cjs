// Runs against the local preview in an isolated Chrome profile, including a cold restart.
const { chromium } = require("../target/browser-tests/node_modules/playwright-core");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const url = process.argv[2] || "http://127.0.0.1:4173/";

async function launch(profile, offline = false) {
    const context = await chromium.launchPersistentContext(profile, {
        channel: "chrome", headless: true, args: ["--enable-gpu"],
        viewport: { width: 1200, height: 750 }, hasTouch: true,
    });
    const page = context.pages()[0];
    const errors = [];
    page.on("pageerror", err => { errors.push(err.message); console.error(err); });
    page.on("console", msg => {
        if (["warning", "error"].includes(msg.type())) console.log(msg.text().slice(0, 600));
    });
    try {
        if (offline) await context.setOffline(true);
        const navigation = await page.goto(url);
        if (offline) assert(navigation.fromServiceWorker());
        await page.waitForFunction(() => document.querySelector("#loading").hidden ||
            !document.querySelector("#retry").hidden);
        assert.equal(await page.locator("#loading").isVisible(), false, await page.locator("#loading").textContent());
        await page.waitForFunction(() => document.querySelector("#cache").textContent === "Ready offline");
        await page.waitForTimeout(700);
        assert.deepEqual(errors, []);
        const scale = () => page.evaluate(() => window.perimeterZoom());
        if (offline) {
            const restored = await scale();
            await page.addInitScript(() => Object.defineProperty(navigator, "gpu", {value: undefined}));
            await page.reload();
            await page.waitForSelector("#retry:visible");
            assert.equal(await page.locator("#status").textContent(), "WebGPU required");
            console.log("Unsupported WebGPU message OK");
            return restored;
        }

        const bearing = page.locator("#bearing");
        assert.equal(await bearing.textContent(), "315°");
        const cdp = await context.newCDPSession(page);
        const manifest = await cdp.send("Page.getAppManifest");
        assert.deepEqual(manifest.errors, []);
        assert.deepEqual((await cdp.send("Page.getInstallabilityErrors")).installabilityErrors, []);
        console.log("Bevy started, manifest and installability OK, offline cache ready");
        await page.screenshot({path: "target/desktop.png"});
        await page.keyboard.down("d");
        await page.waitForFunction(() => document.querySelector("#bearing").textContent !== "315°");
        await page.keyboard.up("d");
        await page.mouse.move(500, 400);
        await page.mouse.wheel(0, 200);
        await page.waitForFunction(() => window.perimeterZoom() !== 1);
        const beforePinch = await scale();
        await page.setViewportSize({width: 390, height: 844});
        await page.waitForFunction(() => document.querySelector("canvas").width < document.querySelector("canvas").height);
        const start = await bearing.textContent();
        for (const [type, xs] of [
            ["touchStart", [80]], ["touchMove", [200]], ["touchEnd", []],
            ["touchStart", [100, 240]], ["touchMove", [60, 280]], ["touchEnd", []],
        ]) {
            const touchPoints = xs.map((x, id) => ({x, y: 440, id}));
            await cdp.send("Input.dispatchTouchEvent", {type, touchPoints});
            await page.waitForTimeout(125);
        }
        assert.notEqual(await bearing.textContent(), start);
        assert(await scale() < beforePinch);
        await page.screenshot({path: "target/portrait.png"});
        await page.setViewportSize({width: 844, height: 390});
        await page.waitForFunction(() => document.querySelector("canvas").width > document.querySelector("canvas").height);
        await page.waitForTimeout(300);
        await page.screenshot({path: "target/landscape.png"});
        assert.deepEqual(errors, []);
        console.log("Keyboard, wheel, portrait / landscape resize, touch drag and pinch OK");
        return await scale();
    } finally {
        await page.screenshot({path: "target/browser-last.png"});
        await context.close();
    }
}

(async () => {
    const profile = fs.mkdtempSync("target/browser-tests/profile-");
    try {
        const saved = await launch(profile);
        const restored = await launch(profile, true);
        assert.equal(restored, saved);
        console.log("Offline Chrome restart and IndexedDB zoom restoration OK", restored);
    } finally {
        fs.rmSync(profile, {recursive: true, force: true});
    }
})().catch(error => { console.error(error); process.exitCode = 1; });
