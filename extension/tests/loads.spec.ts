import { chromium, expect, test } from "@playwright/test";
import { fileURLToPath } from "node:url";

const extension = fileURLToPath(
  new URL("../.output/chrome-mv3", import.meta.url),
);

test("the extension loads in Chromium", async () => {
  const browser = await chromium.launchPersistentContext("", {
    channel: "chromium", // The full browser. The default headless one has no extensions.
    args: [
      `--disable-extensions-except=${extension}`,
      `--load-extension=${extension}`,
    ],
  });

  try {
    const worker =
      browser.serviceWorkers()[0] ??
      (await browser.waitForEvent("serviceworker"));
    const name = await worker.evaluate(() => chrome.runtime.getManifest().name);
    expect(name).toBe("Anti Gaming");
  } finally {
    await browser.close();
  }
});
