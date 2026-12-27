import { test, expect, type Page } from "@playwright/test";

// The game has its own tests in game/src. These tests check that the page gives it a screen, a keyboard and a mouse.

/** The number of different colors in a small copy of the picture. */
function countColors(page: Page) {
  return page.evaluate(async () => {
    // the game draws earlier in the same frame, so the picture is still there
    await new Promise(requestAnimationFrame);
    const canvas = document.querySelector("canvas");
    const copy = new OffscreenCanvas(80, 60).getContext("2d");
    if (!canvas || !copy) return 0;
    copy.drawImage(canvas, 0, 0, 80, 60);
    return new Set(new Uint32Array(copy.getImageData(0, 0, 80, 60).data.buffer)).size;
  });
}

/** Address of the book that the eyes point at. The list is empty when there is no such book. */
function readAddress(page: Page) {
  return page.locator(".address").allTextContents();
}

test.describe("Library of Babel", () => {
  const errors: string[] = [];

  test.beforeEach(async ({ page }) => {
    errors.length = 0;
    page.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    page.on("pageerror", (error) => errors.push(error.message));
    // Only pretend to lock the mouse: a real lock slows down every frame of the headless browser.
    await page.addInitScript(() => {
      let locked: Element | null = null;
      Object.defineProperty(document, "pointerLockElement", { get: () => locked });
      HTMLCanvasElement.prototype.requestPointerLock = async function () {
        await null;
        locked = this;
        document.dispatchEvent(new Event("pointerlockchange"));
      };
    });
    await page.goto("/");
    await expect(page.locator(".address")).toHaveText(/^Floor 0 · Wall \d · Shelf \d · Book \d+$/);
  });

  test.afterEach(() => expect(errors).toEqual([]));

  test("shows the library", async ({ page }) => {
    await expect.poll(() => countColors(page)).toBeGreaterThan(100);
    await expect(page.locator(".hint")).toBeVisible();
    await page.screenshot({ path: "e2e/screenshots/01-library.png" });
  });

  test("keys turn the eyes", async ({ page }) => {
    const before = await readAddress(page);
    await page.keyboard.down("ArrowLeft");
    await expect.poll(() => readAddress(page)).not.toEqual(before);
    await page.keyboard.up("ArrowLeft");
    await page.screenshot({ path: "e2e/screenshots/02-turned.png" });
  });

  test("the mouse turns the eyes after a click", async ({ page }) => {
    const before = await readAddress(page);
    await page.mouse.move(200, 300);
    await page.mouse.click(200, 300);
    await expect(page.locator(".hint")).toHaveCount(0);
    expect(await readAddress(page)).toEqual(before);
    await page.mouse.move(500, 300);
    await expect.poll(() => readAddress(page)).not.toEqual(before);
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

  test("the picture comes back after the graphics card was lost", async ({ page }) => {
    await expect.poll(() => countColors(page)).toBeGreaterThan(100);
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
    await expect.poll(() => countColors(page)).toBeGreaterThan(100);
  });
});
