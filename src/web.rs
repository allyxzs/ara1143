//! Trilingual page for ARA 1143 (EN default, PT, ES).
//! Hero component: a large closed-caption bar over communication cards.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1143 — Hearing Support</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#0c2a52,transparent),radial-gradient(820px 520px at 112% 112%,#082f49,transparent),#040a16;color:#f0f9ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(125,211,252,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e0f2fe;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#38bdf8,#2563eb);color:#ffffff}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#bae6fd;max-width:780px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(125,211,252,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.captionbar{margin-top:18px;background:#000000;border:2px solid #38bdf8;border-radius:18px;padding:26px 28px;box-shadow:0 0 34px rgba(56,189,248,.45);display:flex;flex-wrap:wrap;gap:16px;align-items:center}
.cc{flex:0 0 auto;border:3px solid #ffffff;border-radius:10px;padding:4px 12px;font-weight:900;font-size:22px;letter-spacing:2px;color:#ffffff}
.captiontext{flex:1 1 280px;font-size:clamp(22px,3.6vw,38px);font-weight:800;line-height:1.3;color:#ffffff}
.captiontext .who{color:#7dd3fc}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:14px;margin-top:14px}
.env{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:2px solid rgba(125,211,252,.35);cursor:pointer;min-width:0}
.env.sel{border-color:#38bdf8;box-shadow:0 0 22px rgba(56,189,248,.4)}
.env h3{margin:0 0 6px;font-size:19px;overflow-wrap:anywhere}
.env .big{font-size:52px;font-weight:900;line-height:1;color:#ffffff}
.env .band{display:inline-block;border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;margin-left:10px;vertical-align:middle;background:#2563eb;color:#fff}
.env.accessible .band{background:#0284c7}.env.partial .band{background:#2563eb}.env.difficult .band{background:#b45309}.env.very_difficult .band{background:#be123c}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.15);margin-top:12px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#e0f2fe,#38bdf8,#2563eb)}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.chip{border-radius:999px;padding:5px 12px;font-size:13px;font-weight:700;border:1px solid rgba(125,211,252,.5);color:#e0f2fe}
.chip.off{opacity:.45;text-decoration:line-through}
.meta{color:#bae6fd;font-size:14px;line-height:1.6;margin-top:10px}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#38bdf8}
.stats{display:flex;flex-wrap:wrap;gap:14px;margin-top:14px}
.stat{flex:1 1 180px;border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(125,211,252,.3)}
.stat small{color:#7dd3fc;font-weight:800;text-transform:uppercase;letter-spacing:1px}
.stat b{display:block;font-size:40px;margin-top:6px;color:#ffffff;overflow-wrap:anywhere}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(125,211,252,.4);background:#030712;color:#f0f9ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#38bdf8,#2563eb);color:#ffffff;cursor:pointer;margin-top:12px}
.note{color:#a5d8f5;font-size:14px;line-height:1.6;margin-top:16px}
.warn{border:1px solid rgba(244,63,94,.55);background:rgba(244,63,94,.1);border-radius:18px;padding:16px 20px;margin-top:18px;color:#ffe4e6;line-height:1.6}
ul{line-height:1.7}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1143 · CC</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="captionbar" aria-live="polite"><span class="cc">CC</span><div class="captiontext" id="captiontext">–</div></div>
<p class="note" data-i18n="caption"></p>
<section class="card"><h2 data-i18n="environments"></h2><div class="grid" id="grid"></div>
<div class="stats">
<div class="stat"><small data-i18n="mean"></small><b id="mean">–</b></div>
<div class="stat"><small data-i18n="worst"></small><b id="worst">–</b></div>
<div class="stat"><small data-i18n="best"></small><b id="best">–</b></div>
</div>
<h3 data-i18n="fixes"></h3><ul id="fixlist"></ul>
<p class="note" data-i18n="formula"></p></section>
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div>
<h3 data-i18n="plan"></h3><ul id="planlist"></ul></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<div class="warn" data-i18n="limits"></div></div>
<script>
const I18N={
en:{title:"Hearing Support",subtitle:"Captions-first practical support for hearing accessibility — score every communication environment, see what blocks understanding and get a concrete support plan, private and offline.",caption:"Live caption bar — it reads the selected environment out loud on screen, the way closed captions should.",environments:"Communication environments",fixes:"Practical fixes for the selected environment",ranking:"Ranking, hardest first",plan:"Consolidated support plan",try:"Score your environments",tryhint:"Paste JSON like the example with noise and lighting from 0 to 10, captions and hearing loop as true or false, and distance in metres — assessed locally.",analyze:"Score environments",limits:"Honest limits — health: this is practical accessibility and communication support, NOT medical advice or a diagnosis. It does not replace an ENT doctor, a speech-language therapist, an audiologist or professional hearing-aid fitting. Sudden hearing loss means seek professional care urgently, on the same day. Persistent tinnitus means see a professional.",formula:"Transparent formula — score = 45 base + 20 captions + 15 hearing loop + 2 x lighting − 3 x noise − distance in metres (up to 20), clamped to 0–100.",score:"score",noise:"noise",lighting:"lighting",distance:"distance",captions:"Captions",loop:"Hearing loop",on:"on",off:"off",accessible:"accessible",partial:"partial",difficult:"difficult",very_difficult:"very difficult",enable_captions:"Turn on captions or subtitles",hearing_loop:"Ask for or install a hearing loop",reduce_noise:"Reduce background noise",improve_lighting:"Improve lighting on faces for lip-reading",sit_closer:"Sit closer to the speaker",written_summary:"Ask for a written summary",visual_alerts:"Add visual alerts (lights, vibrating alarms)",mean:"Mean score",worst:"Hardest",best:"Most accessible",affected:"environments",ok:"Environments updated.",err:"Invalid JSON or values.",nofixes:"No fixes needed here — keep the captions on.",speaking:"now showing"},
pt:{title:"Apoio de Audição",subtitle:"Apoio prático com legendas em primeiro lugar para acessibilidade auditiva — pontue cada ambiente de comunicação, veja o que bloqueia a compreensão e receba um plano de apoio concreto, privado e offline.",caption:"Barra de legenda ao vivo — ela mostra o ambiente selecionado na tela, do jeito que as legendas devem funcionar.",environments:"Ambientes de comunicação",fixes:"Correções práticas para o ambiente selecionado",ranking:"Ranking, do mais difícil ao mais acessível",plan:"Plano de apoio consolidado",try:"Pontue seus ambientes",tryhint:"Cole JSON como o exemplo, com ruído e iluminação de 0 a 10, legendas e loop magnético como true ou false e distância em metros — avaliado localmente.",analyze:"Pontuar ambientes",limits:"Limites honestos — saúde: isto é apoio prático de acessibilidade e comunicação, NÃO é aconselhamento médico nem diagnóstico. Não substitui otorrino, fonoaudiólogo, audiologista nem ajuste profissional de aparelho auditivo. Perda auditiva súbita significa procurar atendimento profissional com urgência, no mesmo dia. Zumbido persistente significa procurar um profissional.",formula:"Fórmula transparente — nota = 45 de base + 20 legendas + 15 loop magnético + 2 x iluminação − 3 x ruído − distância em metros (até 20), limitada a 0–100.",score:"nota",noise:"ruído",lighting:"iluminação",distance:"distância",captions:"Legendas",loop:"Loop magnético",on:"ligado",off:"desligado",accessible:"acessível",partial:"parcial",difficult:"difícil",very_difficult:"muito difícil",enable_captions:"Ligar legendas",hearing_loop:"Pedir ou instalar loop magnético",reduce_noise:"Reduzir o ruído de fundo",improve_lighting:"Melhorar a iluminação dos rostos para leitura labial",sit_closer:"Sentar mais perto de quem fala",written_summary:"Pedir um resumo por escrito",visual_alerts:"Adicionar alertas visuais (luzes, alarmes vibratórios)",mean:"Nota média",worst:"Mais difícil",best:"Mais acessível",affected:"ambientes",ok:"Ambientes atualizados.",err:"JSON ou valores inválidos.",nofixes:"Nenhuma correção necessária aqui — mantenha as legendas ligadas.",speaking:"mostrando agora"},
es:{title:"Apoyo Auditivo",subtitle:"Apoyo práctico con subtítulos en primer lugar para la accesibilidad auditiva — puntúa cada entorno de comunicación, mira qué bloquea la comprensión y recibe un plan de apoyo concreto, privado y sin conexión.",caption:"Barra de subtítulos en vivo — muestra el entorno seleccionado en pantalla, como deben funcionar los subtítulos.",environments:"Entornos de comunicación",fixes:"Correcciones prácticas para el entorno seleccionado",ranking:"Ranking, del más difícil al más accesible",plan:"Plan de apoyo consolidado",try:"Puntúa tus entornos",tryhint:"Pega JSON como el ejemplo, con ruido e iluminación de 0 a 10, subtítulos y bucle magnético como true o false y distancia en metros — evaluado localmente.",analyze:"Puntuar entornos",limits:"Límites honestos — salud: esto es apoyo práctico de accesibilidad y comunicación, NO es consejo médico ni diagnóstico. No sustituye al otorrino, al logopeda, al audiólogo ni al ajuste profesional del audífono. La pérdida auditiva súbita significa buscar atención profesional con urgencia, el mismo día. El tinnitus persistente significa consultar a un profesional.",formula:"Fórmula transparente — nota = 45 de base + 20 subtítulos + 15 bucle magnético + 2 x iluminación − 3 x ruido − distancia en metros (hasta 20), limitada a 0–100.",score:"nota",noise:"ruido",lighting:"iluminación",distance:"distancia",captions:"Subtítulos",loop:"Bucle magnético",on:"activado",off:"desactivado",accessible:"accesible",partial:"parcial",difficult:"difícil",very_difficult:"muy difícil",enable_captions:"Activar subtítulos",hearing_loop:"Pedir o instalar un bucle magnético",reduce_noise:"Reducir el ruido de fondo",improve_lighting:"Mejorar la iluminación de los rostros para la lectura labial",sit_closer:"Sentarse más cerca de quien habla",written_summary:"Pedir un resumen por escrito",visual_alerts:"Añadir alertas visuales (luces, alarmas vibratorias)",mean:"Nota media",worst:"Más difícil",best:"Más accesible",affected:"entornos",ok:"Entornos actualizados.",err:"JSON o valores no válidos.",nofixes:"No hacen falta correcciones aquí — mantén los subtítulos activados.",speaking:"mostrando ahora"}};
let lang=localStorage.getItem("ara1143-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],a=data.ranking[sel];
 document.getElementById("captiontext").innerHTML='<span class="who">['+t.speaking+': '+a.name+']</span> '+t.score+' '+a.score.toFixed(1)+' / 100 — '+t[a.band];
 document.getElementById("grid").innerHTML=data.ranking.map((r,i)=>
  '<div class="env '+r.band+(i===sel?" sel":"")+'" data-i="'+i+'"><h3>'+r.name+'</h3><span class="big">'+r.score.toFixed(1)+'</span><span class="band">'+t[r.band]+'</span>'
  +'<div class="bar"><i style="width:'+r.score+'%"></i></div>'
  +'<div class="chips"><span class="chip'+(r.captions?"":" off")+'">CC '+t.captions+' '+t[r.captions?"on":"off"]+'</span>'
  +'<span class="chip'+(r.hearing_loop?"":" off")+'">'+t.loop+' '+t[r.hearing_loop?"on":"off"]+'</span></div>'
  +'<div class="meta">'+t.noise+' '+r.noise+'/10 · '+t.lighting+' '+r.lighting+'/10 · '+t.distance+' '+r.distance_m+' m</div></div>').join("");
 document.getElementById("mean").textContent=data.mean_score.toFixed(2);
 document.getElementById("worst").textContent=data.worst;
 document.getElementById("best").textContent=data.best;
 document.getElementById("fixlist").innerHTML=a.fixes.length?a.fixes.map(x=>"<li>"+t[x]+"</li>").join(""):"<li>"+t.nofixes+"</li>";
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.name+'</strong><span>'+t.score+' '+r.score.toFixed(1)+' · '+t[r.band]+'</span></div>').join("");
 document.getElementById("planlist").innerHTML=data.plan.map(p=>"<li>"+t[p.code]+" — "+p.environments+" "+t.affected+"</li>").join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1143-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/support",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({environments:[{name:"Classroom A",noise:3,captions:true,hearing_loop:true,lighting:8,distance_m:4},{name:"Busy cafe",noise:9,captions:false,hearing_loop:false,lighting:5,distance_m:2}]},null,2);
apply();
</script></body></html>
"#;
