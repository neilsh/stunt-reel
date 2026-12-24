const fs=require('fs');const [,,dir,kit,base,people,flm,n='6']=process.argv;
const {B}=require(dir+'/wbench.js');const r=f=>new Uint8Array(fs.readFileSync(f));
const b=new B(r(kit),r(base),r(people),r(flm));const T=f=>{const t=performance.now();const v=f();return [Math.round(performance.now()-t),v]};
for(let i=0;i<+n;i++){const s=T(()=>b.scene()),c=T(()=>b.clone_only()),p=T(()=>b.plan());console.log(`scene ${s[0]} world_build ${s[1].toFixed(0)} clone ${c[0]} clone+plan ${p[0]}`)}
