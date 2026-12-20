// Runs against the local preview in an isolated Chrome profile, including a cold restart.
const { chromium } = require("../target/browser-tests/node_modules/playwright-core");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const url = process.argv[2] || "http://127.0.0.1:4173/";

async function workshop(page, cdp) {
    const button = id => page.locator("#" + id);
    const choose = async n => {
        await page.locator(`#catalog [data-edit="${n}"]`).click();
        await page.waitForSelector(`#catalog [data-edit="${n}"][aria-pressed="true"]`);
    };
    const budget = n => page.waitForFunction(value =>
        document.querySelector("#credits").textContent === String(value), n, {timeout:3500});
    const purchase = async n => {
        await button("place").click({timeout:3000});
        await budget(n);
    };
    await button("build").click();
    await budget(240);
    await choose(2);
    await page.mouse.click(633,408);
    await purchase(224);
    await choose(4);
    await purchase(209);
    await choose(1);
    await purchase(199);
    await choose(8);
    await button("rotate").click();
    await purchase(139);
    await choose(7);
    await purchase(109);
    await page.screenshot({path:"target/workshop.png"});
    await button("undo").click();
    await budget(139);
    await button("redo").click();
    await budget(109);
    await cdp.send("Emulation.setTouchEmulationEnabled", {enabled:true, maxTouchPoints:5});
    for (const [width,height] of [[390,844],[844,390],[568,320]]) {
        await page.setViewportSize({width,height});
        await page.waitForTimeout(250);
        await page.screenshot({path:"target/workshop-"+width+".png"});
    }
    const tap = async id => {
        const {x,y,width,height} = await button(id).boundingBox();
        await cdp.send("Input.dispatchTouchEvent", {type:"touchStart",touchPoints:[{x:x+width/2,y:y+height/2}]});
        await cdp.send("Input.dispatchTouchEvent", {type:"touchEnd",touchPoints:[]});
    };
    await tap("undo");
    await budget(139);
    await tap("redo");
    await budget(109);
    // Tap the T-joint seven mesh units down the southeast arm. Its beam and
    // armor should detach with it. The surface gun on the long beam stays.
    await tap("remove");
    await page.waitForSelector('#remove[aria-pressed="true"]');
    await cdp.send("Input.dispatchTouchEvent", {type:"touchStart",touchPoints:[{x:333.5,y:209.5}]});
    await cdp.send("Input.dispatchTouchEvent", {type:"touchEnd",touchPoints:[]});
    await page.waitForTimeout(120);
    await tap("place");
    await budget(164);
    await tap("undo");
    await budget(109);
    await tap("done");
    await page.waitForSelector("#workshop",{state:"hidden"});
    await tap("action");
    await page.waitForFunction(() => document.querySelector("#action").textContent === "Pause");
    await page.waitForTimeout(600);
    await page.screenshot({path:"target/built.png"});
    await cdp.send("Emulation.setTouchEmulationEnabled", {enabled:false});
    await page.setViewportSize({width:1200,height:750});
    await page.reload();
    await page.waitForFunction(() => document.querySelector("#loading").hidden);
    await page.waitForTimeout(400);
    console.log("Construction, three mount types, budget, undo, redo and mobile combat launch OK");
}

async function launch(profile, offline = false) {
    const context = await chromium.launchPersistentContext(profile, {
        channel: "chrome", headless: true, args: ["--enable-gpu"],
        viewport: { width: 1200, height: 750 },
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
            await page.goto(new URL("?stress", url).href);
            await page.waitForFunction(() => document.querySelector("#metrics").textContent.includes("2000 shots"));
            assert.match(await page.locator("#metrics").textContent(), /500 drones/);
            console.log("Offline stress scene", await page.locator("#metrics").textContent());
            await page.screenshot({path: "target/stress.png"});
            assert.deepEqual(errors, []);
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
        await workshop(page,cdp);
        await page.keyboard.down("d");
        await page.waitForFunction(() => document.querySelector("#bearing").textContent !== "315°");
        await page.keyboard.up("d");
        await page.keyboard.press("r");
        await page.waitForFunction(() => document.querySelector("#bearing").textContent === "315°");
        await page.mouse.move(500, 400);
        await page.mouse.down();
        await page.waitForTimeout(80);
        await page.mouse.move(600, 400, {steps: 10});
        await page.waitForFunction(() => document.querySelector("#bearing").textContent === "351°");
        await page.mouse.up();
        await page.mouse.wheel(0, 200);
        await page.waitForFunction(() => window.perimeterZoom() !== 1);
        const beforePinch = await scale();
        await cdp.send("Emulation.setTouchEmulationEnabled", {enabled: true, maxTouchPoints: 5});
        await page.setViewportSize({width: 390, height: 844});
        await page.waitForFunction(() => document.querySelector("canvas").width < document.querySelector("canvas").height);
        await page.waitForTimeout(200);
        const start = await bearing.textContent();
        let afterDrag;
        for (const [type, xs] of [
            ["touchStart", [80]], ["touchMove", [200]], ["touchEnd", []],
            ["touchStart", [100, 240]], ["touchMove", [60, 280]], ["touchEnd", []],
        ]) {
            const touchPoints = xs.map((x, id) => ({x, y: 440, id}));
            await cdp.send("Input.dispatchTouchEvent", {type, touchPoints});
            await page.waitForTimeout(125);
            if (type === "touchMove" && xs.length === 1) afterDrag = await bearing.textContent();
        }
        assert.notEqual(afterDrag, start);
        assert.equal(await bearing.textContent(), afterDrag, "Pinch rotated the tower");
        assert(await scale() < beforePinch);
        const savedZoom = await scale();
        for (const side of ["left", "right"]) {
            const button = page.locator("#" + side);
            const {x, y, width, height} = await button.boundingBox();
            const old = parseInt(await bearing.textContent());
            await cdp.send("Input.dispatchTouchEvent", {type: "touchStart",
                touchPoints: [{x: x + width/2, y: y + height/2}]});
            await page.waitForTimeout(240);
            await cdp.send("Input.dispatchTouchEvent", {type: "touchEnd", touchPoints: []});
            await page.waitForTimeout(160);
            const end = parseInt(await bearing.textContent());
            const delta = (end - old + 540) % 360 - 180;
            assert(side === "left" ? delta < -5 : delta > 5, side + " moved " + delta);
            await page.waitForTimeout(110);
            assert.equal(parseInt(await bearing.textContent()), end, "Turn stuck after release");
        }
        assert.equal(await scale(), savedZoom);
        await page.screenshot({path: "target/portrait.png"});
        await page.setViewportSize({width: 844, height: 390});
        await page.waitForFunction(() => document.querySelector("canvas").width > document.querySelector("canvas").height);
        await page.waitForTimeout(300);
        await page.screenshot({path: "target/landscape.png"});
        await page.setViewportSize({width: 568, height: 320});
        await page.waitForTimeout(300);
        await page.screenshot({path: "target/compact.png"});
        assert.equal(await scale(), savedZoom);
        await page.locator("#reset").click();
        await page.waitForFunction(() => window.perimeterZoom() === 1 &&
            document.querySelector("#bearing").textContent === "315°");
        await page.keyboard.press("-");
        await page.waitForFunction(() => window.perimeterZoom() > 1);
        await page.waitForTimeout(400);
        assert.deepEqual(errors, []);
        console.log("Keyboard, reset, drag, zoom, resize, pinch and both hold controls OK");
        await page.setViewportSize({width: 390, height: 844});
        await page.waitForTimeout(250);
        const action = page.locator("#action");
        const ready = await action.boundingBox();
        await cdp.send("Input.dispatchTouchEvent", {type: "touchStart",
            touchPoints: [{x: ready.x + 20, y: ready.y + 20}]});
        await cdp.send("Input.dispatchTouchEvent", {type: "touchEnd", touchPoints: []});
        await page.waitForFunction(() => document.querySelector("#kills").textContent === "01");
        await page.screenshot({path:"target/first-hit.png"});
        await action.click();
        await page.waitForFunction(() => document.querySelector("#action").textContent === "Resume");
        await page.waitForTimeout(300);
        assert.equal(await page.locator("#hp").textContent(), "100%");
        await page.keyboard.press("Enter");
        await page.waitForFunction(() => document.querySelector("#action").textContent === "Pause");
        await page.waitForFunction(() => document.querySelector("#hp").textContent !== "100%");
        await page.waitForFunction(() => document.querySelector("#phase").textContent === "Core lost");
        assert.equal(await page.locator("#hp").textContent(), "0%");
        await page.screenshot({path:"target/defeat.png"});
        await page.setViewportSize({width:1200,height:750});
        await page.waitForTimeout(200);
        await action.click();
        await page.waitForFunction(() => document.querySelector("#hp").textContent === "100%");
        await page.waitForFunction(() => document.querySelector("#kills").textContent === "01");
        assert.deepEqual(errors, []);
        console.log("Start, automatic fire, pause, resume, damage, defeat and retry OK");
        if (process.env.PERIMETER_CLEAR) {
            // Aim via real mouse drags, following the authored lanes after the first kill.
            const lanes = [35,112,248,200,142,56,75,340,265,232,178,32,8,306,253,121,140,182,85,12,288,166,112];
            for (const [index, target] of lanes.entries()) {
                const current = parseInt(await bearing.textContent());
                const degrees = (target - current + 540) % 360 - 180;
                await page.mouse.move(600,375);
                await page.mouse.down();
                await page.waitForTimeout(60);
                await page.mouse.move(600 + degrees * 750 / 270,375,{steps:4});
                await page.mouse.up();
                await page.waitForFunction(n => Number(document.querySelector("#kills").textContent) >= n,
                    index + 2, {timeout:7000});
            }
            assert.equal(await page.locator("#hp").textContent(), "100%");
            assert.equal(await page.locator("#phase").textContent(), "Wave clear");
            await page.screenshot({path:"target/clear.png"});
            console.log("Wave cleared using mouse drags with full core HP");
        }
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
