// Identical standalone copies travel with Grid Rush and Dither Proof.
import { GlobalFonts, loadImage } from "@napi-rs/canvas";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import woff from "wawoff2";

function asset(file, expected) {
  const bytes = readFileSync(file);
  if (createHash("sha256").update(bytes).digest("hex") !== expected)
    throw Error("Restore the original kujolang.ai asset: " + file);
  return bytes;
}

const font = asset("DepartureMono-Regular.woff2", "5b4fed1daa90708aa9c6ee1190abca9dc22164a1c1def0020386e46b61038cfb");
if (!GlobalFonts.register(Buffer.from(await woff.decompress(font)), "Departure Mono"))
  throw Error("Cannot load Departure Mono");

// Supply raster dimensions only. Keep the complete square and transparent cutout.
const svg = asset("K.svg", "cecb66eae65116fadf29a93ce3adae28956b17cfaf1e8d9e0910c280935ef412");
const mark = await loadImage(Buffer.from(svg.toString().replace(
  "<svg ", '<svg width="1527" height="1536" ',
)));
if (mark.width !== 1527 || mark.height !== 1536) throw Error("Invalid Kujo mark");

export function logo(ctx, x, y, height, dark = false) {
  const width = height * mark.width / mark.height;
  const pad = dark ? height * 0.05 : 0;
  ctx.save();
  ctx.fillStyle = "#fff";
  ctx.fillRect(x - pad, y - pad, width + 2 * pad, height + 2 * pad);
  ctx.drawImage(mark, x, y, width, height);
  ctx.restore();
}
