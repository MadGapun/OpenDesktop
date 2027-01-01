// Pictures of the public release page for the wiki. Usage: node guide-release-page.mjs OUTPUT_DIRECTORY [de|en]
import { chromium } from "playwright-core";

const [output, language = "de"] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "msedge" });
const page = await browser.newPage({ viewport: { width: 1200, height: 900 }, locale: language === "de" ? "de-DE" : "en-US", colorScheme: "light" });
await page.goto("https://github.com/MadGapun/OpenDesktop/releases/latest", { waitUntil: "load" });
// The file list is only loaded once it is on the screen.
await page.locator("include-fragment[src*=expanded_assets]").first().evaluate((list) => list.parentElement.scrollIntoView({ block: "center" }));
const link = page.locator('a[href*="/DesktopPlus-Setup-"][href$=".exe"]').first();
await link.waitFor({ timeout: 60000 });
await link.scrollIntoViewIfNeeded();
await page.waitForTimeout(2000);
const area = await link.boundingBox();
await page.evaluate(({ x, y, width, height }) => {
  const ring = document.createElement("div");
  Object.assign(ring.style, {
    position: "fixed", zIndex: 99999, boxSizing: "border-box", border: "4px solid #ff7a1a", borderRadius: "10px",
    left: `${x - 34}px`, top: `${y - 9}px`, width: `${width + 46}px`, height: `${height + 18}px`,
  });
  document.body.append(ring);
}, area);
const top = Math.max(0, Math.min(area.y - 190, 900 - 460));
await page.screenshot({ path: `${output}/01-download.png`, clip: { x: 0, y: top, width: 1200, height: 460 } });
await browser.close();
