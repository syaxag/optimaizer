"use strict";
const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const read = (f) => fs.readFileSync(require("node:path").join(__dirname, "..", "ui", f), "utf8");
const T = (s,v={}) => s.replace(/\{(\w+)\}/g,(m,k)=>v[k] ?? m);

// Valores fijados con el cálculo que usaba el antiguo servidor: el índice de Mediciones no debe cambiar sin querer.
test("bench index keeps its values including noise, zeros and missing values", () => {
 const ctx=vm.createContext({T,LOCALE:"es"});
 vm.runInContext(read("bench-metrics.js"),ctx);
 const base={fps_avg:100,fps_low:60,boot_s:12,stall_p99:400,stalls_s:1.5,idle_cpu:2,processes:100,services:100,startup:5,ram_used:10,cpu_single:1800,cpu_multi:12000,mem_bw:45.2,mem_lat:68.4};
 const want={0:100,0.01:100,0.02:100.45802946975837,0.04:98.91252342697628,0.08:98.45552625293003,0.5:92.00954704436408,1:86.5819649777655,"-0.5":114.36777757607916};
 for(const [delta,expected] of Object.entries(want)) {
   const after=Object.fromEntries(Object.entries(base).map(([k,v])=>[k,v*(1+Number(delta))]));
   assert.ok(Math.abs(ctx.benchIndex(base,after)-expected)<1e-9, `delta ${delta}`);
 }
 assert.equal(ctx.benchIndex({},{}),null);
 assert.equal(ctx.benchIndex({startup:0},{startup:1}),null);
});

test("library shares one scan for 0, 50 and 200 games and refreshes preferences",async()=>{
 for(const count of [0,50,200]){
  let scans=0, priority=false;
  const ctx=vm.createContext({invoke:async(cmd)=>{
   if(cmd==="list_installed_games"){scans++;return Array.from({length:count},(_,i)=>({exe:i+".exe",path:"C:\\Games\\"+i+".exe"}));}
   return cmd==="list_persistent_priorities"&&priority?["0.exe"]:[];
  }});
  vm.runInContext(read("game-library.js"),ctx);
  assert.equal(scans,0);
  await Promise.all([ctx.installedGames(),ctx.installedGames()]);
  assert.equal(scans,1);
  priority=true;
  const games=await ctx.installedGames();
  if(count)assert.equal(games[0].priority,true);
  await ctx.installedGames(true);
  assert.equal(scans,2);
 }
});

test("automatic update stops when a game, capture, hidden window or focus changes at second 7", async()=>{
 for(const reason of ["game","hidden","focus","waiting","recording","processing"]){
  let tick,installed=0,focus=true;
  const node={querySelector(){return this},classList:{add(){},remove(){}},addEventListener(){},remove(){}};
  const state={};
  const ctx=vm.createContext({state,T,TAURI:{core:{Channel:class{}}},$:()=>node,
   document:{createElement:()=>node,body:{appendChild(){}},hasFocus:()=>focus,querySelector:()=>null,addEventListener(){},removeEventListener(){}},
   trapDialogFocus:()=>()=>{},isTopModal:()=>true,
   esc:String,icon:()=>"",setInterval:f=>(tick=f,1),clearInterval(){},
   invoke:async()=>{installed++}
  });
  vm.runInContext(read("updater.js"),ctx);
  ctx.showUpdate({portable:false},false);
  for(let i=0;i<7;i++)tick();
  if(reason==="game")state.gameActive=true;
  if(reason==="hidden")state.hidden=true;
  if(reason==="focus")focus=false;
  if(["waiting","recording","processing"].includes(reason))state.fpsg={state:reason};
  tick();
  assert.equal(installed,0);
  assert.equal(state.updPending,true);
 }
});

test("import deduplicates, requires risk acceptance and exposes partial failures",async()=>{
 let handler;const calls=[],results=[],questions=[];
 const node={addEventListener(_,f){handler=f},click(){}};
 const tweaks=[{id:"risky",name:"Risk",confirm:true,warning:"WARNING"},{id:"normal",name:"Normal"}];
 const state={catalog:{tweaks},status:{},busy:false};
 const ctx=vm.createContext({$,T,state,tweakSupported:()=>null,fit:()=>({v:"same"}),
  ask:async(...a)=>(questions.push(a),true),toast(){},loadApplied(){},renderScore(){},refreshStatus(){},
  taskBegin:()=>"task-1",taskStepStart:()=>0,taskStepFinish(){},taskFinish(){},
  showResult:(...a)=>results.push(a),invoke:async(cmd,a)=>(calls.push(a.id),{ok:a.id==="risky",message:"Denied",reboot:true})
 });
 function $(){return node}
 vm.runInContext(read("import.js"),ctx);
 await handler({target:{files:[{text:async()=>JSON.stringify({app:"Optimaizer",tweaks:["risky","risky","normal","unknown"]})}]}});
 assert.deepEqual(calls,["normal","risky"]);
 assert.equal(questions[0][1],"WARNING");
 assert.equal(results[0][1].level,"warn");
 assert.equal(results[0][1].rows[0][1],"Denied");
 calls.length=0;
 ctx.ask=async()=>false;
 await handler({target:{files:[{text:async()=>JSON.stringify({app:"Optimaizer",tweaks:["risky"]})}]}});
 assert.equal(calls.length,0);
});

test("preparing a game shows partial status and refreshes after failure",async()=>{
 let handler,result,refreshes=0;
 const box={querySelector:()=>true};
 const button={dataset:{instOn:"1",instPath:"C:\\Games\\x.exe",instExe:"x.exe"},addEventListener(_,f){handler=f}};
 const app=read("app.js");
 const code=app.slice(app.indexOf("async function loadInstalledGames()"),app.indexOf('$("#inst-refresh")'));
 const ctx=vm.createContext({$:()=>box,$$:()=>[button],gamePathKey:(g)=>`${(g.source||"").toLowerCase()}|${(g.name||g.exe||"").toLowerCase()}`,installedGames:async()=>[{name:"Game",source:"Steam",exe:"x.exe",path:"C:\\Games\\x.exe",detectedPath:"C:\\Games\\x.exe",detectedExe:"x.exe",managed:false,priority:false,gpu:false}],
  loading:()=>"",T,esc:String,stagger(){},invoke:async()=>({ok:false,rows:[["GPU","OK"],["CPU","Denied"]]}),
  showResult:(_,r)=>result=r,toast(){},loadPersistent:()=>refreshes++,loadGpuPrefs(){},loadAutoGame(){}});
 vm.runInContext(code,ctx);
 await ctx.loadInstalledGames();await handler();
 assert.equal(result.level,"warn");
 assert.equal(result.rows[1][1],"Denied");
 assert.equal(button.disabled,false);
 assert.equal(refreshes,1);
});
