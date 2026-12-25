// Run from the production copy. No network or credential access without --allow-tts.
import { readFileSync, writeFileSync, existsSync, mkdirSync } from "node:fs";
import { execFileSync as run } from "node:child_process";
import { createHash } from "node:crypto";
import { plan } from "./timeline.mjs";
const json = (f) => JSON.parse(readFileSync(f, "utf8"));
const { seconds } = plan(json("story.json"));
const config = json("voice.json");
const {
  voice_id = "nPczCjzI2devNBz1zQrb",
  model_id = "eleven_v4",
  settings = { stability: 0.5 },
  cues,
  duck_db = 13,
  bed_db = -4,
  attack_ms = 250,
  release_ms = 650,
} = config;
function check(ok, msg) {
  if (!ok) throw Error(msg);
}
check(
  /^[a-zA-Z0-9]{10,64}$/.test(voice_id) && /^eleven_[a-z0-9_]+$/.test(model_id),
  "Invalid voice or model",
);
check(Array.isArray(cues) && cues.length, "Write narration cues first");
for (const [v, min, max] of [
  [duck_db, 0, 30],
  [bed_db, -40, 0],
  [attack_ms, 10, 2000],
  [release_ms, 10, 4000],
])
  check(Number.isFinite(v) && v >= min && v <= max, "Invalid mix controls");
let prev = 0;
const jobs = cues.map(({ start, end, text, spoken }, i) => {
  check(
    Number.isFinite(start) &&
      Number.isFinite(end) &&
      start >= prev &&
      end - start >= 0.5 &&
      end <= seconds &&
      typeof text === "string" &&
      text.trim(),
    "Invalid or overlapping cue " + (i + 1),
  );
  prev = end;
  if (spoken !== undefined)
    check(typeof spoken === "string" && spoken.trim(), "Invalid spoken copy");
  const body = JSON.stringify({
    text: spoken ?? text,
    model_id,
    voice_settings: settings,
  });
  const id = createHash("sha256")
    .update(voice_id + "mp3_44100_192" + body)
    .digest("hex");
  return { body, path: "takes/" + id + ".mp3", start, end, text };
});
writeFileSync("transcript.txt", jobs.map((j) => j.text).join("\n\n") + "\n");
const missing = (
  process.argv.includes("--audition") ? jobs.slice(0, 1) : jobs
).filter((j) => !existsSync(j.path));
console.log(
  model_id,
  jobs.length,
  "cues,",
  missing.length,
  "missing,",
  missing.reduce((a, j) => a + JSON.parse(j.body).text.length, 0),
  "uncached characters",
);
if (process.argv.includes("--plan")) process.exit(0);
if (missing.length) {
  check(
    process.argv.includes("--allow-tts"),
    "Missing takes. Use --allow-tts only for approved generation.",
  );
  const key =
    process.env.ELEVENLABS_API_KEY ||
    run(
      "security",
      [
        "find-generic-password",
        "-s",
        "kujo-videoops-elevenlabs",
        "-a",
        "videoops",
        "-w",
      ],
      { encoding: "utf8" },
    ).trim();
  mkdirSync("takes", { recursive: true });
  for (const job of missing) {
    if (existsSync(job.path)) continue;
    const res = await fetch(
      "https://api.elevenlabs.io/v1/text-to-speech/" +
        voice_id +
        "?output_format=mp3_44100_192",
      {
        method: "POST",
        redirect: "error",
        headers: { "xi-api-key": key, "Content-Type": "application/json" },
        body: job.body,
        signal: AbortSignal.timeout(90000),
      },
    );
    if (!res.ok) {
      const err = await res.json().catch(() => ({}));
      throw Error(
        "ElevenLabs " +
          res.status +
          " " +
          String(err.detail?.status ?? "request failed").slice(0, 70),
      );
    }
    const bytes = Buffer.from(await res.arrayBuffer());
    check(
      bytes.length > 10000 &&
        res.headers.get("content-type")?.startsWith("audio/"),
      "Incomplete audio",
    );
    writeFileSync(job.path, bytes, { flag: "wx" });
    if (process.argv.includes("--audition")) break;
  }
}
if (process.argv.includes("--audition")) {
  run("ffmpeg", [
    "-loglevel",
    "error",
    "-y",
    "-i",
    jobs[0].path,
    "audition.wav",
  ]);
  process.exit(0);
}
const rate = 48000;
const samples = (t) => Math.round(t * rate);
const n = samples(seconds);
const voice = new Float32Array(n);
const envelope = new Float32Array(n);
function pcm(args) {
  const buf = run(
    "ffmpeg",
    ["-v", "error", ...args, "-ar", "48000", "-f", "f32le", "-"],
    { maxBuffer: 1024 * 1024 * 512 },
  );
  return new Float32Array(buf.buffer, buf.byteOffset, buf.byteLength / 4);
}
function wav(name, array, channels) {
  run(
    "ffmpeg",
    [
      "-v",
      "error",
      "-y",
      "-ar",
      "48000",
      "-ac",
      String(channels),
      "-f",
      "f32le",
      "-i",
      "-",
      "-c:a",
      "pcm_s24le",
      name,
    ],
    { input: Buffer.from(array.buffer) },
  );
}
const db = (x) => 10 ** (x / 20);
const stamp = (t) =>
  new Date(Math.round(t * 1000)).toISOString().slice(11, 23).replace(".", ",");
let subs = [],
  over = [];
for (const [index, job] of jobs.entries()) {
  const { start, end, text, path } = job;
  const length = samples(end - start);
  const decode = (speed) =>
    pcm([
      "-i",
      path,
      "-ac",
      "1",
      "-af",
      "highpass=f=70,aresample=48000,areverse,silenceremove=start_periods=1:start_threshold=-52dB:start_silence=0.09,areverse" +
        (speed > 1 ? ",atempo=" + speed : ""),
    ]);
  let clip = decode(1);
  check(clip.length > rate * 0.2, "No speech in cue " + (index + 1));
  const speed = clip.length / length;
  console.log(index + 1, (clip.length / rate).toFixed(2), speed.toFixed(2));
  if (speed > 1.12) {
    over.push(index + 1);
    continue;
  }
  if (speed > 1) clip = decode(speed * 1.01);
  check(clip.length <= length + rate * 0.025, "Shorten cue " + (index + 1));
  const from = samples(start),
    to = from + Math.min(length, clip.length);
  let peak = 0,
    sum = 0,
    count = 0;
  for (const x of clip) {
    peak = Math.max(peak, Math.abs(x));
    if (Math.abs(x) > 0.006) {
      sum += x * x;
      count++;
    }
  }
  check(count > rate * 0.05, "Empty cue");
  const gain = Math.min(0.8 / peak, db(-16.5) / Math.sqrt(sum / count));
  for (let i = from; i < to; i++)
    voice[i] =
      clip[i - from] * gain * Math.min(1, (i - from) / 240, (to - i) / 480);
  const attack = samples(attack_ms / 1000),
    release = samples(release_ms / 1000);
  for (let i = Math.max(0, from - attack); i < Math.min(n, to + release); i++)
    envelope[i] = Math.max(
      envelope[i],
      Math.min(1, (i - from + attack) / attack, (to + release - i) / release),
    );
  subs.push(
    [
      index + 1,
      stamp(start) + " --> " + stamp(to / rate),
      text.replace(/(.{1,42})(?: +|$)/g, "$1\n").trim(),
    ].join("\n"),
  );
}
check(!over.length, "Rewrite overlong cues: " + over.join(", "));
writeFileSync("captions.srt", subs.join("\n\n") + "\n");
wav("voice.wav", voice, 1);
if (process.argv.includes("--mix")) {
  const music = pcm(["-i", "bed.wav", "-ac", "2"]);
  check(Math.abs(music.length - 2 * n) < rate * 0.03, "Check bed duration");
  const output = new Float32Array(n * 2);
  for (let i = 0; i < n; i++) {
    const level =
      db(bed_db - duck_db * envelope[i]) *
      Math.min(1, i / (rate * 0.3), (n - i) / (rate * 0.7));
    for (let ch = 0; ch < 2; ch++)
      output[i * 2 + ch] = voice[i] + (music[i * 2 + ch] ?? 0) * level;
  }
  // Shutter double-clicks and paper swipes. Fixed noise seed for repeat renders.
  let seed=39873;
  function noiseBurst(time,duration,gain,band,pan,swipe=false){
    let sample=0;
    for(let i=0;i<duration*rate;i++){
      const u=i/(duration*rate);
      seed=(Math.imul(seed,1664525)+1013904223)>>>0;
      sample+=band*((seed/2147483648-1)-sample);
      const hit=sample*gain*(swipe?Math.sin(Math.PI*u)**3:Math.exp(-6*u));
      const at=(samples(time)+i)*2;
      output[at]+=hit*(1-pan);
      output[at+1]+=hit*(1+pan);
    }
  }
  for (const at of [0.06,1.59,3.71,7.8,11.61,15.81,19.2,22.01]){
    if(at>.2)noiseBurst(at-.21,.27,.26,.047,.1,true);
    noiseBurst(at,.067,.21,.55,-.2);
    noiseBurst(at+.064,.105,.17,.33,.22);
  }
  for(const at of [11.8,12.18,13.12,14.03])noiseBurst(at,.28,.14,.18,-.13,true);
  let peak = 0;
  for (const x of output) peak = Math.max(peak, Math.abs(x));
  if (peak > 0.85)
    for (let i = 0; i < output.length; i++) output[i] *= 0.85 / peak;
  wav("mix.wav", output, 2);
}
