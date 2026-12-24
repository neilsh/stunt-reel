// Drives the built player through the cases a kept fit can meet (#3254) and prints what each left:
//   NODE_PATH=$(npm root -g) node kept-models.cjs http://127.0.0.1:4322/stunt-reel/player/
// The site needs the kit under kit/v1/ and films/v1/ holding the two films' .flm.gz.
const { chromium } = require("playwright");
const U=process.argv[2];
const args=["--enable-unsafe-webgpu","--use-angle=vulkan","--enable-features=Vulkan","--disable-vulkan-surface"];
(async()=>{const b=await chromium.launch({args});const c=await b.newContext();const p=await c.newPage();
p.on("pageerror",e=>console.log("PAGEERR",e.message));p.on("console",m=>m.type()=="warning"&&console.log("WARN",m.text().slice(0,150)));
const st=()=>p.evaluate(async()=>({read:!!playerStats.modelsReadAt,fit:!!(playerStats.openFitMs||playerStats.lazyFitMs),film:document.body.dataset.loadedFilm,shapes:document.getElementById("shapes").selectedOptions[0].text,keys:(await (await caches.open("stunt-reel-fitted-v1")).keys()).map(k=>decodeURIComponent(k.url).replace(/([0-9a-f]{6})[0-9a-f]{58}/g,"$1").slice(40)),status:document.getElementById("status").textContent.slice(0,90)}));
const ready=(f)=>p.waitForFunction(f=>playerStats.openOnPageAt&&(!f||document.body.dataset.loadedFilm===f),f,{timeout:40000,polling:100});
const kept=n=>p.waitForFunction(async n=>(await (await caches.open("stunt-reel-fitted-v1")).keys()).some(k=>decodeURIComponent(k.url).split("zips=")[1].split("&")[0].split(",").length===n),n,{timeout:20000,polling:100});
await p.goto(U);await ready();await kept(1);console.log("first",await st());
await p.goto(U+"?film=2786ba7de2e16ac8");await ready("lib:2786ba7de2e16ac8");await kept(2);console.log("people film after base",await st());
await p.goto(U+"?film=a9cb2f8e1cfbb782");await ready("lib:a9cb2f8e1cfbb782");console.log("other film on superset",await st());
await p.evaluate(async()=>{const c=await caches.open("stunt-reel-fitted-v1");const[k]=await c.keys();await c.put(k,new Response(new Uint8Array([255,255,255,255])))});
await p.goto(U+"?film=a9cb2f8e1cfbb782");await ready("lib:a9cb2f8e1cfbb782");await p.waitForTimeout(500);console.log("damaged",await st());
await kept(2);await p.evaluate(async()=>{const c=await caches.open("stunt-reel-fitted-v1");const[k]=await c.keys();await c.put(k,new Response(new Uint8Array([255,255,255,255])))});
await p.addInitScript(()=>{CacheStorage.prototype.delete=()=>Promise.reject(new Error("refused"))});
await p.goto(U+"?film=2786ba7de2e16ac8");await ready("lib:2786ba7de2e16ac8");console.log("damaged, delete refused, people film",await st());
await p.evaluate(()=>{document.querySelector("#pack-list button[aria-label^='Move'][aria-label$='down']").click()});
await p.waitForFunction(()=>/follow the new pack/.test(document.getElementById("status").textContent),null,{timeout:30000,polling:100});await p.waitForTimeout(500);console.log("reordered",await st());
await p.goto(U+"?film=a9cb2f8e1cfbb782");await ready("lib:a9cb2f8e1cfbb782");console.log("reordered, next visit",await st());
await b.close()})().catch(e=>{console.log("FAIL",e.message);process.exit(1)});
