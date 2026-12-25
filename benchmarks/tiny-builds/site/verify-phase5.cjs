const assert=require('node:assert/strict')
const {chromium}=require('playwright')
const fs=require('node:fs')
async function verify() {
  const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  try {
    for (const width of [1440,390,320]) {
      const page=await browser.newPage({viewport:{width,height:960}})
      const errors=[]
      page.on('pageerror',e=>errors.push(e.message))
      page.on('response',r=>{if(r.status()>=400)errors.push(r.url())})
      const base=process.argv[2]||'http://localhost:8787'
      if(!process.argv[2]) await page.route('**/*',route=>{
        const path=new URL(route.request().url()).pathname
        const file='public'+(path==='/'?'/index.html':path==='/phase-5'?'/phase-5.html':path)
        return fs.existsSync(file)?route.fulfill({path:file}):route.fulfill({status:404})
      })
      await page.goto(base+'/')
      await page.waitForFunction(()=>document.querySelector('#chart').children.length>0,null,{timeout:12000})
      await page.locator('.datasets a[href="/phase-5"]').click()
      await page.waitForSelector('.measure',{timeout:10000})
      await page.evaluate(()=>document.fonts.ready)
      for (const [i,expected] of ['902 B','75.2×','0.239 ms','10.827 ms','264 KiB'].entries()) {
        await page.locator('#metrics button').nth(i).click()
        assert((await page.locator('#results').innerText()).includes(expected),expected)
        assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),'overflow '+width)
        assert.equal(await page.locator('#results section').count(),3)
      }
      await page.locator('#metrics button').nth(1).click()
      await page.evaluate(()=>window.scrollTo(0,0))
      await page.screenshot({path:'.wrangler/view-'+width+'.png'})
      assert(await page.evaluate(()=>[...document.images].every(i=>i.naturalWidth>0)))
      assert.deepEqual(errors,[])
      console.log(width,'OK')
      await page.close()
    }
  }finally{await browser.close()}
}
verify().catch(e=>{console.error(e);process.exitCode=1})
