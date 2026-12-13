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
    localStorage.setItem("optimaizer.motion","reduce");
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
   await page.evaluate(()=>{const input=document.querySelector("#compact-mode");input.checked=false;input.dispatchEvent(new Event("change",{bubbles:true}));});
   if(await page.evaluate(()=>localStorage.getItem("optimaizer.compact"))!=="0")throw Error(lang+": compact preference did not reset");
   const viewports=[[931,700],[980,640],[980,760],[1100,760],[1101,760],[1180,760],[1366,768],[1440,900],[1920,1080]];
   await page.evaluate(async()=>{await go("juego");await loadInstalledGames();});
   await page.locator("[data-game-sheet]").first().click();
   await page.locator("[data-profile-name]").fill("Prueba guardada");
   await page.locator("[data-profile-gpu]").check();
   await page.locator(".saved-game-profiles summary").click();
   await page.locator("[data-profile-tweak]").first().check();
   await page.locator("[data-profile-save]").click();
   const savedProfile=await page.evaluate(()=>JSON.parse(localStorage.getItem("optimaizer.gameProfiles.v1"))[0]);
   if(savedProfile.name!=="Prueba guardada"||!savedProfile.gpu||savedProfile.tweaks.length!==1)throw Error(lang+": game profile did not persist the selection");
   await page.locator("[data-profile-edit]").first().click();
   if(await page.locator("[data-profile-name]").inputValue()!=="Prueba guardada"||!(await page.locator("[data-profile-gpu]").isChecked()))throw Error(lang+": editing lost the saved profile");
   // A failed task can generate diagnostics without including its potentially private title.
   await page.evaluate(()=>{const id=taskBegin("C:\\Users\\private-user\\game.exe",1);const step=taskStepStart(id,"PRIVATE_STEP");taskStepFinish(id,step,"error");taskFinish(id,"error");go("tareas");});
   await page.locator("[data-task-diagnostic]").first().click();
   await page.locator("#support-report-preview").waitFor();
   await page.locator('[data-report-section="diagnostic"]').check();
   await page.waitForFunction(()=>document.querySelector("#support-report-preview").textContent.includes("error"));
   const diagnostic=await page.locator("#support-report-preview").textContent();
   if(diagnostic.includes("private-user")||diagnostic.includes("PRIVATE_STEP")||!diagnostic.includes("error"))throw Error(lang+": task diagnostics leak private labels or omit failure status");
   for(const compact of [false,true]){
    await page.evaluate((on)=>{const input=document.querySelector("#compact-mode");input.checked=on;input.dispatchEvent(new Event("change",{bubbles:true}));},compact);
    for(const [width,height] of viewports){
     await page.setViewportSize({width,height});
     for(const view of views){
      await page.evaluate(v=>go(v),view);
      await page.waitForTimeout(35);
      const layout=await page.evaluate(()=>({width:document.documentElement.clientWidth,scroll:document.documentElement.scrollWidth}));
      if(layout.scroll>layout.width+1)throw Error(`${lang}: ${view} overflows horizontally at ${width}x${height} (scroll ${layout.scroll}px)`);
      if(view==="respaldo"){
       const backup=await page.locator(".backup-head").evaluate(el=>{
        const intro=el.firstElementChild.getBoundingClientRect();
        const actions=el.querySelector(".backup-actions").getBoundingClientRect();
        const bounds=el.getBoundingClientRect();
        return {introWidth:intro.width,width:bounds.width,below:actions.top>=intro.bottom,contained:[...el.querySelectorAll("button")].every(button=>{const r=button.getBoundingClientRect();return r.left>=bounds.left-1&&r.right<=bounds.right+1;})};
       });
       if(backup.introWidth<backup.width-1||!backup.below||!backup.contained)throw Error(`${lang}: backup heading or actions clipped at ${width}px (compact ${compact})`);
      }
      if(width<=980){
       const crumbVisible=await page.locator(".crumb").evaluate(el=>getComputedStyle(el).display!=="none");
       if(crumbVisible)throw Error(`${lang}: clipped breadcrumb remains visible at ${width}px`);
      }
      const screenshotDir=process.env.OPTIMAIZER_UI_SCREENSHOT_DIR;
      if(screenshotDir&&["panel","respaldo"].includes(view)&&[931,980,1366,1920].includes(width)){
       fs.mkdirSync(screenshotDir,{recursive:true});
       if(view==="respaldo")await page.evaluate(()=>document.querySelector("#support-report")?.classList.add("hidden"));
       await page.evaluate(()=>document.querySelector("#toast")?.classList.add("hidden"));
       await page.screenshot({path:path.join(screenshotDir,`${lang}-${view}-${compact?"compact":"normal"}-${width}x${height}.png`),fullPage:false});
      }
     }
    }
   }
   await page.evaluate(()=>go("mediciones"));
   await page.evaluate(async()=>{state.fpsg={state:"processing",history:[]};await renderFpsGame();});
   if(await page.locator("#fpsg-start").count())throw Error(lang+": a new capture can be started while results are processing");
   if(!(await page.locator("#fpsgame [role=status]").textContent()).trim())throw Error(lang+": capture processing status is missing");
   await page.evaluate(async()=>{
    state.fpsg={state:"idle",history:[
     {exe:"cs2.exe",at:1,avg_fps:100,low1_fps:60,frametime_p95_ms:10,context:"Dust II · Bajo"},
     {exe:"cs2.exe",at:2,avg_fps:120,low1_fps:70,frametime_p95_ms:8,context:"dust ii · bajo"},
     {exe:"cs2.exe",at:3,avg_fps:110,low1_fps:65,frametime_p95_ms:9,context:"Dust II · Bajo"},
     {exe:"valorant.exe",at:4,avg_fps:200,low1_fps:100,frametime_p95_ms:7,context:""}
    ]}; await renderFpsGame();
   });
   if(!(await page.locator(".fps-median").first().textContent()).includes(lang==="es"?"Mediana de 3":"Median of 3"))throw Error(lang+": comparable median is missing for a repeated game test");
   if(!(await page.locator(".fps-median").last().textContent()).trim())throw Error(lang+": missing-context guidance is blank");
   const screenshotDir=process.env.OPTIMAIZER_UI_SCREENSHOT_DIR;
   if(screenshotDir){
    for(const width of [980,1366]){
     await page.setViewportSize({width,height:768});
     await page.waitForTimeout(30);
     await page.screenshot({path:path.join(screenshotDir,`${lang}-mediciones-${width}x768.png`),fullPage:false});
    }
   }
   for(const scale of [1.25,1.5]){
    const scaled=await browser.newPage({viewport:{width:980,height:640},deviceScaleFactor:scale});
    scaled.on("pageerror",e=>errors.push(`${lang} @${scale}x: ${e.message}`));
    await scaled.addInitScript((language)=>{
     localStorage.setItem("optimaizer.lang",language);
     localStorage.setItem("optimaizer.tour","done");
     localStorage.setItem("optimaizer.motion","reduce");
    },lang);
    await scaled.goto("http://127.0.0.1:"+server.address().port+"/ui/");
    await scaled.waitForFunction(()=>typeof state!=="undefined"&&state.sys);
    const scaledViews=await scaled.locator("section[id^=view-]").evaluateAll(nodes=>nodes.map(x=>x.id.slice(5)));
    for(const view of scaledViews){
     await scaled.evaluate(v=>go(v),view);
     await scaled.waitForTimeout(20);
     const layout=await scaled.evaluate(()=>({width:document.documentElement.clientWidth,scroll:document.documentElement.scrollWidth}));
     if(layout.scroll>layout.width+1)throw Error(`${lang} @${scale}x: ${view} overflows at 980 CSS px`);
    }
    await scaled.close();
   }
   console.log(lang,"responsive matrix passed:",views.length,"views,",viewports.length,"viewport sizes, compact on/off, 125% and 150% scaling");
   await page.close();
  }
  if(errors.length)throw Error(errors.join("\n"));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;}).finally(()=>server.close());
