// Optional release check. Pass the raw timing file and the standalone export.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const {pathToFileURL} = require('node:url');
const playwright = require('playwright-core');
const snapshots = JSON.parse(fs.readFileSync(__dirname+'/public/data.js','utf8').trim().slice('const snapshots = '.length,-1));
function expected(csv) {
  const cases = csv.trim().split('\n').slice(1).map(line=>line.split(',').slice(3,6).map(Number));
  assert.equal(cases.length,60);
  const ratios = [0,1].map(i=>Math.exp(cases.reduce((sum,r)=>sum+Math.log(r[i]/r[2]),0)/cases.length));
  return [...ratios.map(r=>r.toFixed(2)+'×'),'60/60'];
}
async function check() {
  const browser = await playwright.chromium.launch({executablePath:process.env.CHROME_BIN});
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', e => errors.push(e.message));
    for (const path of [__dirname+'/public/index.html',process.argv[2]]) {
      await page.goto(pathToFileURL(path).href);
      assert.equal(await page.locator('#comparison tr').count(),3);
      assert.equal(await page.locator('.gallery img').count(),18);
      for(const [i,{csv}] of snapshots.entries()){
        await page.selectOption('#snapshot',String(i));
        assert.deepEqual(await page.locator('#stats strong').allTextContents(),expected(csv));
        assert.equal(await page.locator('#csv').evaluate(async a=>(await fetch(a.href)).text()),csv);
      }
      await page.selectOption('#snapshot','0');
      const scores=expected(snapshots[0].csv);
      for (const width of [1280,768,390,320]) {
        await page.setViewportSize({width,height:860});
        for (const [metric,count] of [['overall',5],['median',60],['p95',60],['rss',30]]) {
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
        await page.selectOption('#tool','find');
        await page.selectOption('#size','100000');
        await page.selectOption('#sink','file');
        await page.click('button[value="median"]');
        assert.equal(await page.locator('article').count(),2);
        await page.click('button[value="rss"]');
        await page.click('button[value="p95"]');
        assert.equal(await page.inputValue('#sink'),'file');
        await page.click('#reset');
        assert.equal(await page.locator('article').count(),5);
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
