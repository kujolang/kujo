// Optional release check. Pass the raw timing file and the standalone export.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {pathToFileURL} = require('node:url');
const playwright = require('playwright-core');
const chromium = require('@sparticuz/chromium').default;

const raw = fs.readFileSync(process.argv[2], 'utf8').trim().split('\n').slice(1);
const csv = fs.readFileSync(__dirname+'/public/data.js','utf8').split('`')[1];
const summary = csv.trim().split('\n').slice(1);
assert.equal(raw.length, 864);
assert.equal(summary.length, 36);
const previous = fs.readFileSync(__dirname+'/public/baseline.js','utf8').split('`')[1];
const expected = new Set(previous.trim().split('\n').slice(1).map(r=>r.split(',').slice(0,3).join(',')));
const ratios = [0,0];
const seen = new Set();
for (const row of summary) {
  const [name, n, sink, ...numbers] = row.split(',');
  const key = [name,n,sink].join(',');
  assert(!seen.has(key));
  seen.add(key);
  assert(expected.delete(key),key);
  const [original,blood,kujo] = numbers.map(Number);
  assert(kujo < original && kujo < blood,'Median regression: '+key);
  ratios[0] += Math.log(original/kujo);
  ratios[1] += Math.log(blood/kujo);
  const samples = raw.map(line => line.split(',')).filter(r => r.slice(1,4).join(',') === key);
  assert.equal(samples.length,24);
  samples.forEach((r,i) => assert.equal(Number(r[4]),i));
  for (let i=0; i<3; ++i) {
    const ns = samples.map(r => Number(r[i+5])).sort((a,b)=>a-b);
    assert.equal(+numbers[i],Math.round((ns[11]+ns[12])/2000));
    assert.equal(+numbers[i+3],Math.round(ns[22]/1000));
    assert(+numbers[i+6]>0);
  }
}
const scores = [...ratios.map(log => Math.exp(log/36).toFixed(2)+'×'),'36/36'];
console.log(scores);
console.log('36 medians and P95 triplets verified from 2,592 launches');

async function check() {
  const browser = await playwright.chromium.launch({
    args:chromium.args, executablePath:await chromium.executablePath()
  });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    for (const path of [__dirname+'/public/index.html',process.argv[3]]) {
      await page.goto(pathToFileURL(path).href);
      assert.equal(await page.locator('article').count(),3);
      assert.deepEqual(await page.locator("#stats strong").allTextContents(),scores);
      assert.equal(await page.locator('#csv').evaluate(async a => (await fetch(a.href)).text()),csv);
      assert.equal(await page.locator('#comparison tr').count(),7);
      await page.selectOption('#snapshot','baseline');
      assert.deepEqual(await page.locator('#stats strong').allTextContents(),['2.84×','1.40×','29/36']);
      assert.equal(await page.locator('#csv').evaluate(async a => (await fetch(a.href)).text()),previous);
      await page.selectOption('#snapshot','latest');
      for (const width of [1280,768,390,320]) {
        await page.setViewportSize({width,height:860});
        for (const [metric,count] of [['overall',3],['median',36],['p95',36],['rss',18]]) {
          await page.click('button[value="'+metric+'"]');
          assert.equal(await page.locator('article').count(),count);
          assert.equal(await page.locator('#sink').isDisabled(),metric === 'rss');
          assert.equal(await page.evaluate(async () => {
            await document.fonts.ready;
            return document.documentElement.scrollWidth;
          }),width);
          assert.doesNotMatch(await page.innerText('body'),/NaN|undefined|Infinity/);
        }
        await page.click('#reset');
        await page.selectOption('#tool','jq');
        await page.selectOption('#size','100000');
        await page.selectOption('#sink','file');
        await page.click('button[value="median"]');
        assert.equal(await page.locator('article').count(),2);
        await page.click('button[value="rss"]');
        await page.click('button[value="p95"]');
        assert.equal(await page.inputValue('#sink'),'file');
        await page.click('#reset');
        assert.equal(await page.locator('article').count(),3);
        assert.deepEqual(await page.locator("#stats strong").allTextContents(),scores);
      }
      console.log('Chromium metrics, layout, filters, reset and CSV passed',path);
    }
    assert.deepEqual(errors,[]);
  } finally {
    await browser.close();
  }
}
check().catch(e => {console.error(e);process.exitCode=1});
