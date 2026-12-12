"use strict";
const { chromium } = require("playwright");
const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const root = path.resolve(__dirname, "..");
const types = {".html":"text/html",".js":"text/javascript",".css":"text/css",".json":"application/json",".svg":"image/svg+xml",".ttf":"font/ttf"};
const server=http.createServer((req,res)=>{
 const name=path.resolve(root,"."+decodeURIComponent(req.url.split("?")[0]));
 if(!name.startsWith(root+path.sep)){res.writeHead(403).end();return;}
 const file=fs.existsSync(name)&&fs.statSync(name).isDirectory()?path.join(name,"index.html"):name;
 fs.readFile(file,(error,bytes)=>{if(error){res.writeHead(404).end();return;}res.setHeader("Content-Type",types[path.extname(file)]||"application/octet-stream");res.end(bytes);});
});
(async()=>{
 await new Promise(r=>server.listen(0,"127.0.0.1",r));
 const options={headless:true};
 const chrome=process.env.PLAYWRIGHT_CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe";
 if(fs.existsSync(chrome))options.executablePath=chrome;
 const browser=await chromium.launch(options);
 const errors=[];
 try {
  for(const lang of ["es","en"]){
   const page=await browser.newPage({viewport:{width:1400,height:900}});
   page.on("pageerror",e=>errors.push(lang+": "+e.message));
   await page.addInitScript((lang)=>{
    localStorage.setItem("optimaizer.lang",lang);
    localStorage.setItem("optimaizer.tour","done");
   },lang);
   await page.goto("http://127.0.0.1:"+server.address().port+"/ui/");
   await page.waitForFunction(()=>typeof state!=="undefined"&&state.sys);
   await page.evaluate(async()=>{MOCK_BENCH.consent=false;await loadBench();document.querySelectorAll(".modal-bg").forEach(x=>x.remove());});
   const views=await page.locator("section[id^=view-]").evaluateAll(nodes=>nodes.map(x=>x.id.slice(5)));
   for(const view of views){await page.evaluate(v=>go(v),view);await page.waitForTimeout(150);}
   console.log(lang,views.length,"views opened");
   await page.evaluate(()=>go("perfiles"));
   await page.locator("#compare-profiles").click();
   await page.locator("#profile-compare-result table").waitFor();
   await page.selectOption("#profile-compare-a","1");
   await page.evaluate(()=>go("inicio"));
   await page.locator("#startup-summary .startup-summary-grid").waitFor();
   await page.evaluate(()=>go("panel"));
   await page.selectOption('[data-quick-slot="0"]',"ram");
   if(await page.locator('[data-quick-open="0"]').getAttribute("data-go")!=="ram")throw Error(lang+": quick access destination did not update");
   if(await page.evaluate(()=>JSON.parse(localStorage.getItem("optimaizer.quickAccess.v1"))[0])!=="ram")throw Error(lang+": quick access destination was not persisted");
   await page.locator('[data-quick-open="0"]').click();
   await page.waitForFunction(()=>document.querySelector("#view-ram").classList.contains("active"));
   await page.evaluate(()=>go("acerca"));
   await page.evaluate(()=>{const input=document.querySelector("#compact-mode");input.checked=true;input.dispatchEvent(new Event("change",{bubbles:true}));});
   if(!(await page.locator("html").evaluate(e=>e.classList.contains("compact"))))throw Error(lang+": compact mode did not activate");
   if(await page.evaluate(()=>localStorage.getItem("optimaizer.compact"))!=="1")throw Error(lang+": compact preference was not persisted");
   await page.setViewportSize({width:980,height:640});
   const overflow=await page.evaluate(()=>document.documentElement.scrollWidth>document.documentElement.clientWidth);
   if(overflow)throw Error(lang+": compact layout overflows at 980px");
   await page.evaluate(()=>{const input=document.querySelector("#compact-mode");input.checked=false;input.dispatchEvent(new Event("change",{bubbles:true}));});
   if(await page.evaluate(()=>localStorage.getItem("optimaizer.compact"))!=="0")throw Error(lang+": compact preference did not reset");
   await page.close();
  }
  if(errors.length)throw Error(errors.join("\n"));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
