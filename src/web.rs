//! Trilingual page for ARA 1311 (EN default, PT, ES).
//! Hero component: a clickable museum floor plan in turquoise neon.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1311 — Museum Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,rgba(20,224,212,.28),transparent),radial-gradient(820px 520px at 112% 112%,rgba(13,148,136,.35),transparent),#02161a;color:#e6fffa}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(94,234,212,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#99f6e4;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#14e0d4,#2dd4bf);color:#042f2e}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#a7e8e0;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(94,234,212,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.stat{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(94,234,212,.3)}
.stat span{color:#5eead4;font-size:13px;font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.stat b{display:block;font-size:42px;margin-top:4px}
.floor{display:grid;grid-template-columns:repeat(6,1fr);gap:10px;margin-top:14px}
.room{position:relative;border:2px solid rgba(94,234,212,.55);border-radius:8px;padding:14px;min-height:118px;cursor:pointer;background:linear-gradient(150deg,rgba(20,224,212,.16),rgba(255,255,255,.03));transition:.15s;overflow:hidden}
.room:hover{border-color:#14e0d4;box-shadow:0 0 18px rgba(20,224,212,.45)}
.room.sel{border-color:#5eead4;box-shadow:0 0 0 2px #14e0d4,0 0 26px rgba(20,224,212,.6)}
.room.off{border-style:dashed;border-color:rgba(255,255,255,.22);background:rgba(255,255,255,.025);color:#8fb8b4}
.room.w3{grid-column:span 3}.room.w2{grid-column:span 2}.room.w4{grid-column:span 4}
.room strong{display:block;font-size:17px;line-height:1.25;padding-right:38px}
.room small{color:#99f6e4}.room.off small{color:#7d9c99}
.badge{position:absolute;top:10px;right:10px;width:32px;height:32px;border-radius:50%;background:linear-gradient(135deg,#14e0d4,#0d9488);color:#042f2e;font-weight:900;display:flex;align-items:center;justify-content:center;box-shadow:0 0 14px rgba(20,224,212,.8)}
.door{position:absolute;bottom:-2px;left:50%;width:44px;height:8px;margin-left:-22px;background:#02161a;border-top:2px solid rgba(94,234,212,.6);border-radius:6px 6px 0 0}
.story{font-size:19px;line-height:1.6;color:#d9fffa}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:10px}
.chip{border:1px solid rgba(94,234,212,.45);border-radius:999px;padding:5px 12px;font-size:13px;color:#99f6e4}
.stop{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.05);margin-top:10px;border:1px solid rgba(94,234,212,.2)}
.controls{display:flex;flex-wrap:wrap;gap:14px;align-items:end}
label{display:flex;flex-direction:column;gap:6px;font-size:13px;font-weight:700;color:#99f6e4}
input[type=number],input[type=text]{border-radius:14px;border:1px solid rgba(94,234,212,.4);background:#032227;color:#e6fffa;padding:11px 14px;font-size:16px;max-width:180px}
.check{flex-direction:row;align-items:center;font-size:15px;padding-bottom:12px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(94,234,212,.35);background:#032227;color:#e6fffa;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#14e0d4,#2dd4bf);color:#042f2e;cursor:pointer}
.note{color:#8fd8d0;font-size:14px;line-height:1.55;margin-top:16px}
@media(max-width:640px){.floor{grid-template-columns:repeat(2,1fr)}.room.w3,.room.w4{grid-column:span 2}.room.w2{grid-column:span 1}.room{min-height:104px}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1311</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="stats" id="stats"></div>
<section class="card"><h2 data-i18n="plan"></h2><p class="note" data-i18n="planhint"></p>
<div class="floor" id="floor"></div></section>
<section class="card"><h2><span data-i18n="story"></span> — <span id="roomname">–</span></h2>
<p class="story" id="story"></p><div class="chips" id="chips"></div></section>
<section class="card"><h2 data-i18n="route"></h2><div id="stops"></div>
<h3 data-i18n="skipped"></h3><div id="skipped"></div></section>
<section class="card"><h2 data-i18n="tune"></h2><div class="controls">
<label><span data-i18n="budget"></span><input type="number" id="budget" min="5" max="720" step="5"></label>
<label><span data-i18n="interest"></span><input type="text" id="interest"></label>
<label class="check"><input type="checkbox" id="stepfree"> <span data-i18n="stepfree"></span></label>
<button class="btn" id="rebuild" data-i18n="rebuild"></button></div>
<h3 data-i18n="try"></h3><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="build" style="margin-top:12px"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Museum Guide",subtitle:"A floor-plan guide that tells each room's story and builds the best visit route for your time, your interest and step-free access — private and offline.",plan:"Floor plan",planhint:"Numbered rooms are on your route, in walking order. Dashed rooms were skipped. Tap any room to hear its story.",story:"Room story",route:"Your route, stop by stop",skipped:"Skipped this time",tune:"Tune the visit",budget:"Budget (minutes)",interest:"Interest (theme)",stepfree:"Step-free only",rebuild:"Rebuild route",try:"Plan your own museum",tryhint:"Paste JSON like the example ({budgetMinutes, interest, stepFreeOnly, rooms:[...]}) and build the route locally.",build:"Build route",limits:"Honest limits: a local route planner based on the rooms, minutes and appeal you provide. Always confirm opening hours, closures and real accessibility (lifts, ramps, step-free entrances) with the museum itself before you go.",total:"Total",remaining:"Remaining",stops:"Stops",appeal:"Appeal",minutes:"min",theme:"Theme",density:"appeal/min",match:"interest match",onroute:"on the route",skipstep:"skipped: not step-free",skipbudget:"skipped: over budget",accessible:"step-free",stairs:"has steps",clickroom:"Tap a room on the plan.",ok:"Route updated.",err:"Invalid JSON or values."},
pt:{title:"Guia de Museus",subtitle:"Um guia em planta baixa que conta a história de cada sala e monta o melhor roteiro para o seu tempo, seu interesse e acesso sem degraus — privado e offline.",plan:"Planta das salas",planhint:"Salas numeradas estão no seu roteiro, na ordem da caminhada. Salas tracejadas ficaram de fora. Toque numa sala para ouvir a história dela.",story:"História da sala",route:"Seu roteiro, parada a parada",skipped:"Ficaram para a próxima",tune:"Ajuste a visita",budget:"Tempo disponível (minutos)",interest:"Interesse (tema)",stepfree:"Só sem degraus",rebuild:"Remontar roteiro",try:"Planeje seu próprio museu",tryhint:"Cole JSON como o exemplo ({budgetMinutes, interest, stepFreeOnly, rooms:[...]}) e monte o roteiro localmente.",build:"Montar roteiro",limits:"Limites honestos: planejador local de roteiro a partir das salas, minutos e apelo que você fornece. Confirme sempre horários, fechamentos e a acessibilidade real (elevadores, rampas, entradas sem degraus) no museu de verdade antes de ir.",total:"Total",remaining:"Restante",stops:"Paradas",appeal:"Apelo",minutes:"min",theme:"Tema",density:"apelo/min",match:"combina com o interesse",onroute:"no roteiro",skipstep:"fora: tem degraus",skipbudget:"fora: estourou o tempo",accessible:"sem degraus",stairs:"tem degraus",clickroom:"Toque numa sala da planta.",ok:"Roteiro atualizado.",err:"JSON ou valores inválidos."},
es:{title:"Guía de Museos",subtitle:"Una guía en plano que cuenta la historia de cada sala y arma la mejor ruta para tu tiempo, tu interés y el acceso sin escalones — privado y sin conexión.",plan:"Plano de salas",planhint:"Las salas numeradas están en tu ruta, en orden de caminata. Las salas con borde discontinuo quedaron fuera. Toca una sala para escuchar su historia.",story:"Historia de la sala",route:"Tu ruta, parada a parada",skipped:"Quedan para la próxima",tune:"Ajusta la visita",budget:"Tiempo disponible (minutos)",interest:"Interés (tema)",stepfree:"Solo sin escalones",rebuild:"Rearmar ruta",try:"Planifica tu propio museo",tryhint:"Pega JSON como el ejemplo ({budgetMinutes, interest, stepFreeOnly, rooms:[...]}) y arma la ruta localmente.",build:"Armar ruta",limits:"Límites honestos: planificador local de rutas a partir de las salas, minutos y atractivo que aportas. Confirma siempre horarios, cierres y la accesibilidad real (ascensores, rampas, entradas sin escalones) en el museo real antes de ir.",total:"Total",remaining:"Restante",stops:"Paradas",appeal:"Atractivo",minutes:"min",theme:"Tema",density:"atractivo/min",match:"coincide con tu interés",onroute:"en la ruta",skipstep:"fuera: tiene escalones",skipbudget:"fuera: supera el tiempo",accessible:"sin escalones",stairs:"tiene escalones",clickroom:"Toca una sala del plano.",ok:"Ruta actualizada.",err:"JSON o valores no válidos."}};
let lang=localStorage.getItem("ara1311-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("stats").innerHTML=[[t.total,data.totalMinutes+" "+t.minutes],[t.remaining,data.remainingMinutes+" "+t.minutes],[t.stops,data.stops.length],[t.appeal,data.totalAppeal]].map(x=>'<div class="stat"><span>'+x[0]+'</span><b>'+x[1]+'</b></div>').join("");
 const widths=[3,3,2,2,2,4,2,3,2,4,3,3];
 document.getElementById("floor").innerHTML=data.plan.map((p,i)=>
  '<div class="room w'+widths[i%widths.length]+(p.stopOrder?"":" off")+(i===sel?" sel":"")+'" data-i="'+i+'">'
  +(p.stopOrder?'<div class="badge">'+p.stopOrder+'</div>':"")
  +"<strong>"+esc(p.name)+"</strong><small>"+esc(p.theme)+" · "+p.minutes+" "+t.minutes+" · "+t.appeal+" "+p.appeal+"</small>"
  +'<div class="door"></div></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const p=data.plan[sel];
 document.getElementById("roomname").textContent=p?p.name:"–";
 document.getElementById("story").textContent=p?(p.highlight||t.clickroom):t.clickroom;
 if(p){const stop=data.stops.find(s=>s.name===p.name);
  const chips=[t.theme+": "+p.theme,p.minutes+" "+t.minutes,t.appeal+" "+p.appeal,p.stepFree?t.accessible:t.stairs,
   p.stopOrder?("#"+p.stopOrder+" "+t.onroute):(p.skipReason==="step_free"?t.skipstep:t.skipbudget)];
  if(stop){chips.push(t.density+" "+stop.density); if(stop.interestMatch)chips.push(t.match);}
  document.getElementById("chips").innerHTML=chips.map(c=>'<span class="chip">'+esc(c)+"</span>").join("");}
 document.getElementById("stops").innerHTML=data.stops.map(s=>
  '<div class="stop"><strong>'+s.order+". "+esc(s.name)+'</strong><span>'+s.minutes+" "+t.minutes+" · "+t.appeal+" "+s.appeal+(s.interestMatch?" · "+t.match:"")+'</span><span style="flex-basis:100%">'+esc(s.highlight)+"</span></div>").join("");
 document.getElementById("skipped").innerHTML=data.skipped.map(s=>
  '<div class="stop"><strong>'+esc(s.name)+'</strong><span>'+(s.reason==="step_free"?t.skipstep:t.skipbudget)+" · "+s.minutes+" "+t.minutes+"</span></div>").join("");
 document.getElementById("budget").value=data.budgetMinutes;
 document.getElementById("interest").value=data.interest;
 document.getElementById("stepfree").checked=data.stepFreeOnly;}
async function post(body){const r=await fetch("/api/route",{method:"POST",headers:{"Content-Type":"application/json"},body});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1311-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{await post(document.getElementById("input").value);}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("rebuild").onclick=async()=>{try{
 const rooms=data.plan.map(p=>({name:p.name,theme:p.theme,minutes:p.minutes,appeal:p.appeal,stepFree:p.stepFree,highlight:p.highlight}));
 await post(JSON.stringify({budgetMinutes:+document.getElementById("budget").value,interest:document.getElementById("interest").value,stepFreeOnly:document.getElementById("stepfree").checked,rooms}));}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({budgetMinutes:90,interest:"art",stepFreeOnly:true,rooms:[{name:"Print Workshop",theme:"art",minutes:20,appeal:88,stepFree:true,highlight:"A working press prints a fresh poster."},{name:"Clock Tower Stairs",theme:"engineering",minutes:15,appeal:95,stepFree:false,highlight:"Ninety-two steps past the gears."}]},null,2);
apply();
</script></body></html>
"##;
