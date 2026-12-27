import { test, expect, type Page } from "@playwright/test";

// The game has its own tests in game/src. These tests check that the page gives it a screen, a keyboard and a mouse.

/** A small copy of the picture: 60 x 80 pixels, with red, green, blue and alpha of each. */
function readPicture(page: Page) {
  return page.evaluate(() => {
    const canvas = document.querySelector("canvas");
    const copy = new OffscreenCanvas(60, 80).getContext("2d");
    if (!canvas || !copy) return [];
    copy.drawImage(canvas, 0, 0, 60, 80);
    return [...copy.getImageData(0, 0, 60, 80).data];
  });
}

/** The same small copy, made from the screen. The picture lies on its side in the canvas, so this copy does too. */
async function readScreen(page: Page) {
  const screen = (await page.screenshot()).toString("base64");
  return page.evaluate(async (screen) => {
    const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${screen}`)).blob());
    const copy = new OffscreenCanvas(60, 80).getContext("2d");
    copy?.setTransform(0, 1, 1, 0, 0, 0);
    copy?.drawImage(image, 0, 0, 80, 60);
    return [...(copy?.getImageData(0, 0, 60, 80).data ?? [])];
  }, screen);
}

/** The number of pixels with the pale color of the frame around the aimed book. */
function countFramePixels(page: Page) {
  return page.evaluate(() => {
    const canvas = document.querySelector("canvas");
    if (!canvas) return 0;
    const copy = new OffscreenCanvas(canvas.width, canvas.height).getContext("2d");
    copy?.drawImage(canvas, 0, 0);
    const picture = copy?.getImageData(0, 0, canvas.width, canvas.height);
    const colors = new Uint32Array(picture?.data.buffer ?? []);
    return colors.filter((color) => color === 0xffccf0fc).length;
  });
}

/** The mean difference between two pictures, from 0 to 255. */
function compare(a: number[], b: number[]) {
  return a.reduce((sum, value, index) => sum + Math.abs(value - (b[index] ?? 0)), 0) / a.length;
}

/** How much the picture changes in a moment. It is almost 0 when nobody moves. */
async function measureMotion(page: Page) {
  const before = await readPicture(page);
  await page.waitForTimeout(300);
  return compare(await readPicture(page), before);
}

/** Address of the book that the eyes point at. The list is empty when there is no such book. */
function readAddress(page: Page) {
  return page.locator(".address").allTextContents();
}

/** The mouse is free until a click, and free again after Escape. This only pretends: a real lock makes headless frames slow. */
function pretendToLockTheMouse() {
  let locked: Element | null = null;
  const lock = async (element: Element | null) => {
    await null;
    locked = element;
    document.dispatchEvent(new Event("pointerlockchange"));
  };
  Object.defineProperty(document, "pointerLockElement", { get: () => locked });
  HTMLCanvasElement.prototype.requestPointerLock = function () {
    return lock(this);
  };
  document.exitPointerLock = () => void lock(null);
}

test.describe("Library of Babel", () => {
  const errors: string[] = [];

  test.beforeEach(async ({ page }) => {
    errors.length = 0;
    page.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    page.on("pageerror", (error) => errors.push(error.message));
    await page.addInitScript(pretendToLockTheMouse);
  });

  test.describe("open", () => {
    test.beforeEach(async ({ page }) => {
      await page.goto("/");
      await expect(page.locator(".address")).toHaveText(/^Floor -?\d+ · Wall \d · Shelf \d · Book \d+$/);
    });

    test.afterEach(() => expect(errors).toEqual([]));

    test("shows the library", async ({ page }) => {
      await expect.poll(async () => new Set(await readPicture(page)).size).toBeGreaterThan(100);
      await expect(page.locator(".hint")).toBeVisible();
      await page.screenshot({ path: "e2e/screenshots/01-library.png" });
    });

    test("the screen shows the picture upright", async ({ page }) => {
      // the text and the dot are not in the picture
      await expect.poll(async () => compare(await readScreen(page), await readPicture(page))).toBeLessThan(4);
    });

    test.describe("on a scaled screen", () => {
      test.use({ deviceScaleFactor: 1.5 });
      test("a pixel of the picture is a pixel of the screen", async ({ page }) => {
        const size = () => page.locator("canvas").evaluate((canvas: HTMLCanvasElement) => [canvas.height, canvas.width]);
        await expect.poll(size).toEqual([1200, 900]);
      });
    });

    test("the picture follows the window", async ({ page }) => {
      // the canvas lies on its side: its rows are the columns of the picture
      const ratio = () => page.locator("canvas").evaluate((canvas: HTMLCanvasElement) => canvas.height / canvas.width);
      expect(await ratio()).toBeCloseTo(800 / 600, 1);
      await page.setViewportSize({ width: 900, height: 300 });
      await expect.poll(ratio).toBeCloseTo(3, 1);
    });

    test("a key turns the eyes until it goes up", async ({ page }) => {
      const before = await readAddress(page);
      await page.keyboard.down("ArrowLeft");
      await expect.poll(() => readAddress(page)).not.toEqual(before);
      expect(await measureMotion(page)).toBeGreaterThan(3);
      await page.keyboard.up("ArrowLeft");
      await expect.poll(() => measureMotion(page)).toBeLessThan(1);
      await page.screenshot({ path: "e2e/screenshots/02-turned.png" });
    });

    test("a copy of the game that answers late does not stop the others", async ({ page }) => {
      const answerLate = () => {
        const answer = self.postMessage.bind(self) as (...message: unknown[]) => void;
        Object.assign(self, { postMessage: (...message: unknown[]) => setTimeout(() => answer(...message), 40) });
      };
      const copy = page.workers().find((worker) => worker.url().includes("copy"));
      test.skip(!copy, "WebKit does not show the copies to a test");
      await copy?.evaluate(answerLate);
      await page.keyboard.down("ArrowLeft");
      await expect.poll(() => measureMotion(page)).toBeGreaterThan(3);
      await page.keyboard.up("ArrowLeft");
      await expect.poll(() => measureMotion(page)).toBeLessThan(1);
      await expect.poll(async () => compare(await readScreen(page), await readPicture(page))).toBeLessThan(4);
      const fps = Number.parseInt((await page.locator(".meter").textContent()) ?? "");
      expect(fps).toBeLessThan(55);
    });

    test("a key does not stay down when the window loses the keyboard", async ({ page }) => {
      await page.keyboard.down("ArrowLeft");
      await expect.poll(() => measureMotion(page)).toBeGreaterThan(3);
      await page.evaluate(() => window.dispatchEvent(new Event("blur")));
      await expect.poll(() => measureMotion(page)).toBeLessThan(1);
    });

    test("the mouse turns the eyes from the first click until it is free again", async ({ page }) => {
      const address = page.locator(".address");
      const [first = ""] = await readAddress(page);
      await page.mouse.move(200, 300);
      await page.mouse.click(200, 300);
      await expect(page.locator(".hint")).toHaveCount(0);
      expect(await readAddress(page)).toEqual([first]);
      expect(first).toContain("Floor -1 · Wall 5");
      // wall 0 is to the right of wall 5, and floor 0 is above floor -1
      await page.mouse.move(400, 300);
      await expect(address).toContainText("Wall 0");
      await page.mouse.move(200, 300);
      await expect(address).toHaveText(first);
      await page.mouse.move(200, 100);
      await expect(address).toContainText("Floor 0 · Wall 5");
      await page.evaluate(() => document.exitPointerLock());
      await expect(page.locator(".hint")).toBeVisible();
      const [last = ""] = await readAddress(page);
      await page.mouse.move(400, 300);
      await expect(address).toHaveText(last);
    });

    test("the aimed book has a frame, on this floor and on another one", async ({ page }) => {
      const turn = (movementX: number, movementY: number) =>
        page.evaluate((way) => void document.dispatchEvent(new MouseEvent("mousemove", way)), { movementX, movementY });
      await page.mouse.click(400, 300);
      await expect(page.locator(".hint")).toHaveCount(0);
      await expect(page.locator(".address")).toContainText("Floor -1");
      await expect.poll(() => countFramePixels(page)).toBeGreaterThan(20);
      await turn(-600, 0);
      await expect(page.locator(".address")).toContainText("Floor 0");
      await expect.poll(() => countFramePixels(page)).toBeGreaterThan(20);
      // down to the steps
      await turn(212, 1000);
      await expect(page.locator(".address")).toHaveCount(0);
      await expect.poll(() => countFramePixels(page)).toBe(0);
    });

    test("a click opens a book, A and D flip pages, Space closes it", async ({ page }) => {
      const [address = ""] = await readAddress(page);
      await page.mouse.click(400, 300);
      await expect(page.locator(".hint")).toHaveCount(0);
      await page.mouse.click(400, 300);
      await expect(page.locator("h1")).toHaveText(address);
      await expect(page.locator("text")).toHaveCount(80);
      await expect(page.locator("section p")).toHaveText(["1", "2"]);
      await page.screenshot({ path: "e2e/screenshots/03-book.png" });
      await page.keyboard.press("KeyD");
      await expect(page.locator("section p")).toHaveText(["3", "4"]);
      await page.keyboard.press("KeyA");
      await expect(page.locator("section p")).toHaveText(["1", "2"]);
      await page.keyboard.press("Space");
      await expect(page.locator("article")).toHaveCount(0);
      expect(await readAddress(page)).toEqual([address]);
    });

    test("both pages of a book fit into a narrow window", async ({ page }) => {
      await page.setViewportSize({ width: 480, height: 600 });
      await page.mouse.click(200, 300);
      await expect(page.locator(".hint")).toHaveCount(0);
      await page.mouse.click(200, 300);
      const [left, right] = await Promise.all([page.locator("svg").first().boundingBox(), page.locator("svg").last().boundingBox()]);
      expect(left?.x).toBeGreaterThanOrEqual(0);
      expect((right?.x ?? 0) + (right?.width ?? 0)).toBeLessThanOrEqual(480);
    });

    test("the game stays 2.5D: no script uses WebGL or WebGPU", async ({ page }) => {
      const scripts = await page.locator("script").evaluateAll((all) => all.map((script) => (script as HTMLScriptElement).src));
      const copies = page.workers().map((worker) => worker.url());
      expect(copies.length).toBeGreaterThan(0);
      const answers = await Promise.all([...scripts, ...copies].map((url) => page.request.get(url)));
      const sources = await Promise.all(answers.map((answer) => answer.text()));
      expect(sources.filter((source) => /webgl|webgpu/i.test(source))).toEqual([]);
    });

    test("the frames per second are at the top left", async ({ page }) => {
      const meter = page.locator(".meter");
      await expect(meter).toHaveText(/^\d+ fps$/);
      const box = await meter.evaluate((meter) => {
        const range = document.createRange();
        range.selectNodeContents(meter);
        const { left, top, right } = range.getBoundingClientRect();
        return { left, top, right };
      });
      expect(Math.max(box.left, box.top)).toBeLessThan(30);
      expect(box.right).toBeLessThan(120);
      await page.keyboard.press("F3");
      await expect(meter).toHaveCount(0);
    });
  });

  test("says why it cannot open", async ({ page }) => {
    await page.addInitScript(() => {
      HTMLCanvasElement.prototype.transferControlToOffscreen = () => {
        throw new Error("This browser cannot draw");
      };
    });
    await page.goto("/");
    await expect(page.locator("main")).toContainText("This browser cannot draw");
  });

  test("says when it stops", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator(".address")).toBeVisible();
    const breakScreen = () => {
      OffscreenCanvasRenderingContext2D.prototype.putImageData = () => {
        throw new Error("the screen is on fire");
      };
    };
    await Promise.all(page.workers().map((worker) => worker.evaluate(breakScreen)));
    await page.keyboard.down("ArrowLeft");
    await expect(page.locator("main")).toContainText("the screen is on fire");
    // later errors do not hide the reason
    await page.mouse.move(300, 300);
    await page.keyboard.press("KeyW");
    await expect(page.locator("main")).toContainText("the screen is on fire");
  });
});
