import { test, expect, type Page } from "@playwright/test";

// The game has its own tests in game/src. These tests check that the page gives it a screen, a keyboard and a mouse.

/** A small copy of the picture: 80 x 60 pixels, with red, green, blue and alpha of each. */
function readPicture(page: Page) {
  return page.evaluate(async () => {
    // the game draws earlier in the same frame, so the picture is still there
    await new Promise(requestAnimationFrame);
    const canvas = document.querySelector("canvas");
    const copy = new OffscreenCanvas(80, 60).getContext("2d");
    if (!canvas || !copy) return [];
    copy.drawImage(canvas, 0, 0, 80, 60);
    return [...copy.getImageData(0, 0, 80, 60).data];
  });
}

/** The number of pixels with the pale color of the frame around the aimed book. */
function countFramePixels(page: Page) {
  return page.evaluate(async () => {
    await new Promise(requestAnimationFrame);
    const canvas = document.querySelector("canvas");
    if (!canvas) return 0;
    const copy = new OffscreenCanvas(canvas.width, canvas.height).getContext("2d");
    copy?.drawImage(canvas, 0, 0);
    const colors = new Uint32Array(copy?.getImageData(0, 0, canvas.width, canvas.height).data.buffer ?? []);
    const isPale = (color: number) => (color & 255) > 250 && Math.abs(((color >> 8) & 255) - 240) < 4 && Math.abs(((color >> 16) & 255) - 204) < 4;
    return colors.filter(isPale).length;
  });
}

/** The mean difference between two pictures, from 0 to 255. */
function compare(a: number[], b: number[]) {
  return a.reduce((sum, value, index) => sum + Math.abs(value - (b[index] ?? 0)), 0) / a.length;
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
      const picture = await readPicture(page);
      expect(new Set(picture).size).toBeGreaterThan(100);
      await expect(page.locator(".hint")).toBeVisible();
      await page.screenshot({ path: "e2e/screenshots/01-library.png" });
    });

    test("the picture follows the window", async ({ page }) => {
      const ratio = () => page.locator("canvas").evaluate((canvas: HTMLCanvasElement) => canvas.width / canvas.height);
      expect(await ratio()).toBeCloseTo(800 / 600, 1);
      await page.setViewportSize({ width: 900, height: 300 });
      await expect.poll(ratio).toBeCloseTo(3, 1);
    });

    test("a key turns the eyes until it goes up", async ({ page }) => {
      const before = await readAddress(page);
      await page.keyboard.down("ArrowLeft");
      await expect.poll(() => readAddress(page)).not.toEqual(before);
      await page.keyboard.up("ArrowLeft");
      const after = await readPicture(page);
      await page.waitForTimeout(300);
      expect(compare(await readPicture(page), after)).toBeLessThan(3);
      await page.screenshot({ path: "e2e/screenshots/02-turned.png" });
    });

    test("a key does not stay down when the window loses the keyboard", async ({ page }) => {
      await page.keyboard.down("ArrowLeft");
      await page.evaluate(() => window.dispatchEvent(new Event("blur")));
      const after = await readPicture(page);
      await page.waitForTimeout(300);
      expect(compare(await readPicture(page), after)).toBeLessThan(3);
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
      await turn(0, 1000);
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

    test("the same picture comes back after the graphics card was lost", async ({ page }) => {
      const before = await readPicture(page);
      const isLost = await page.evaluate(async () => {
        const gl = document.querySelector("canvas")?.getContext("webgl2");
        const card = gl?.getExtension("WEBGL_lose_context");
        card?.loseContext();
        const isLost = gl?.isContextLost();
        await new Promise((resolve) => setTimeout(resolve, 100));
        card?.restoreContext();
        return isLost;
      });
      expect(isLost).toBe(true);
      await expect.poll(async () => compare(await readPicture(page), before)).toBeLessThan(3);
    });
  });

  test("says why it cannot open", async ({ page }) => {
    await page.addInitScript(() => {
      HTMLCanvasElement.prototype.getContext = () => null;
    });
    await page.goto("/");
    await expect(page.locator("main")).toContainText("no WebGL 2");
  });

  test("says when it stops", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator(".address")).toBeVisible();
    await page.evaluate(() => {
      WebGL2RenderingContext.prototype.drawArraysInstanced = () => {
        throw new Error("the card is on fire");
      };
    });
    await expect(page.locator("main")).toContainText("the card is on fire");
    // later errors do not hide the reason
    await page.mouse.move(300, 300);
    await page.keyboard.press("KeyW");
    await expect(page.locator("main")).toContainText("the card is on fire");
  });
});
