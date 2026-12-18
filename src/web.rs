use crate::json;
use crate::nucleo::{churn_json, demo_request, plan_churn};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19310;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1931 — Ice Cream Churn Lab</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#38bdf838,transparent),radial-gradient(820px 520px at 112% 112%,#a78bfa2e,transparent),#070b14;color:#eef4fb}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#38bdf8,#a78bfa);color:#0a0e16}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:780px;line-height:1.55}
.layout{display:grid;gap:18px;margin-top:20px;grid-template-columns:.9fr 1.1fr}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:36px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.hero{background:linear-gradient(150deg,#38bdf824,rgba(255,255,255,.04) 55%)}
.hero svg{width:100%;height:auto;display:block}
form{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px}
label{display:flex;flex-direction:column;gap:6px;color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.06em;min-width:0}
input,select{border-radius:14px;border:1px solid rgba(255,255,255,.22);background:#050a12;color:#eef4fb;padding:12px;font-size:16px;min-width:0;width:100%}
.btn{border:0;border-radius:999px;padding:13px 26px;font-weight:800;background:linear-gradient(90deg,#38bdf8,#a78bfa);color:#0a0e16;cursor:pointer;margin-top:16px;font-size:16px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:32px;display:block;overflow-wrap:anywhere}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #38bdf8}
.row.warn{border-left-color:#f87171}.row b{overflow-wrap:anywhere}.row span{color:#a9bccd}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
@media(max-width:760px){.layout{grid-template-columns:1fr!important}.wrap{padding:14px}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1931</strong><span style="padding:8px 4px;color:#a9bccd" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="layout">
<section class="card hero"><h2 data-i18n="hero"></h2><div id="hero"></div></section>
<section class="card"><h2 data-i18n="plan"></h2><form id="form"><label><span data-i18n="f_batch_ml"></span><input id="in-batch_ml" type="number" step="100" value="1000"></label><label><span data-i18n="f_style"></span><select id="in-style"><option value="gelato" selected>gelato</option><option value="french">french</option><option value="american">american</option><option value="sorbet">sorbet</option></select></label><label><span data-i18n="f_flavor"></span><select id="in-flavor"><option value="vanilla">vanilla</option><option value="chocolate">chocolate</option><option value="pistachio" selected>pistachio</option><option value="strawberry">strawberry</option><option value="coffee">coffee</option><option value="mango">mango</option></select></label><label><span data-i18n="f_scoop_ml"></span><input id="in-scoop_ml" type="number" step="10" value="100"></label></form>
<button class="btn" id="run" data-i18n="run"></button><p id="msg" class="note"></p></section>
</div>
<div class="kpis"><div class="kpi"><span data-i18n="k_fat_pct"></span><b id="k-fat_pct">–</b></div><div class="kpi"><span data-i18n="k_sugar_pct"></span><b id="k-sugar_pct">–</b></div><div class="kpi"><span data-i18n="k_churn_min"></span><b id="k-churn_min">–</b></div><div class="kpi"><span data-i18n="k_scoops"></span><b id="k-scoops">–</b></div></div>
<section class="card" style="margin-top:18px"><h2 data-i18n="results"></h2><div id="rows"></div>
<h2 data-i18n="warnings" style="margin-top:22px"></h2><div id="warns"></div></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en": {"title": "Ice Cream Churn Lab", "subtitle": "Base ratios, fat and sugar balance and a churn plan — a cold lab on your machine only.", "hero": "Scoop cone swirls", "plan": "Design the base", "results": "Notebook rows", "run": "Churn plan", "ok": "Plan updated locally.", "err": "Check the values and try again.", "limits": "Honest limits: percentages are estimates from typical ingredient composition; pasteurize custard bases properly and follow your churner manual and food-safety guidance for dairy and eggs.", "warnings": "Honest warnings", "local": "127.0.0.1 · offline · EN / PT / ES", "f_batch_ml": "Batch (ml)", "f_style": "Style", "f_flavor": "Flavor", "f_scoop_ml": "Scoop (ml)", "k_fat_pct": "Fat", "k_sugar_pct": "Sugar", "k_churn_min": "Churn time", "k_scoops": "Scoops"}, "pt": {"title": "Laboratório de Sorvete Artesanal", "subtitle": "Proporções da base, equilíbrio de gordura e açúcar e plano de batimento — um laboratório gelado só na sua máquina.", "hero": "Casquinha com bolas", "plan": "Desenhe a base", "results": "Linhas do caderno", "run": "Planejar sorvete", "ok": "Plano atualizado localmente.", "err": "Confira os valores e tente de novo.", "limits": "Limites honestos: os percentuais são estimativas de composição típica dos ingredientes; pasteurize bases com gema corretamente e siga o manual da sorveteira e as orientações de segurança alimentar para laticínios e ovos.", "warnings": "Avisos honestos", "local": "127.0.0.1 · offline · EN / PT / ES", "f_batch_ml": "Lote (ml)", "f_style": "Estilo", "f_flavor": "Sabor", "f_scoop_ml": "Bola (ml)", "k_fat_pct": "Gordura", "k_sugar_pct": "Açúcar", "k_churn_min": "Batimento", "k_scoops": "Bolas"}, "es": {"title": "Laboratorio de Helado Artesanal", "subtitle": "Proporciones de la base, equilibrio de grasa y azúcar y plan de batido — un laboratorio frío solo en tu máquina.", "hero": "Cono con bolas", "plan": "Diseña la base", "results": "Filas del cuaderno", "run": "Planificar helado", "ok": "Plan actualizado localmente.", "err": "Revisa los valores e inténtalo otra vez.", "limits": "Límites honestos: los porcentajes son estimaciones de composición típica de los ingredientes; pasteuriza bien las bases con yema y sigue el manual de la heladera y la guía de seguridad alimentaria para lácteos y huevos.", "warnings": "Avisos honestos", "local": "127.0.0.1 · offline · EN / PT / ES", "f_batch_ml": "Lote (ml)", "f_style": "Estilo", "f_flavor": "Sabor", "f_scoop_ml": "Bola (ml)", "k_fat_pct": "Grasa", "k_sugar_pct": "Azúcar", "k_churn_min": "Batido", "k_scoops": "Bolas"}};
let lang=localStorage.getItem("ara1931-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function el(id){return document.getElementById(id);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||"");
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data;
 [["fat_pct", "%"], ["sugar_pct", "%"], ["churn_min", "min"], ["scoops", ""]].forEach(function(kv){el("k-"+kv[0]).textContent=(d[kv[0]]===undefined?"–":d[kv[0]])+(kv[1]?" "+kv[1]:"");});
 el("rows").innerHTML=(d.rows||[]).map(function(r){return '<div class="row"><b>'+r.label+'</b><span>'+r.value+'</span><span>'+(r.note||"")+'</span></div>';}).join("");
 el("warns").innerHTML=(d.warnings||[]).map(function(w){return '<div class="row warn"><b>'+w+'</b></div>';}).join("");
 el("hero").innerHTML=heroSVG(d);}
function heroSVG(d){const cols={gelato:"#38bdf8",french:"#fbbf24",american:"#f9a8d4",sorbet:"#fb923c"};
 const c=cols[d.style]||"#38bdf8";
 let s='<svg viewBox="0 0 520 340" role="img"><polygon points="205,190 315,190 260,326" fill="#d97706"/>';
 for(let i=0;i<4;i++){s+='<line x1="'+(218+i*7)+'" y1="'+(222+i*26)+'" x2="'+(302-i*7)+'" y2="'+(222+i*26)+'" stroke="#92400e" stroke-width="5"/>';}
 s+='<circle cx="260" cy="140" r="72" fill="'+c+'"/><circle cx="192" cy="176" r="48" fill="#a78bfa"/><circle cx="328" cy="176" r="48" fill="#f9a8d4"/>';
 s+='<path d="M214 118 q46 -34 92 0 q-46 20 -92 0" fill="rgba(255,255,255,.55)"/>';
 s+='<circle cx="260" cy="56" r="16" fill="#f87171"/><text x="260" y="148" text-anchor="middle" fill="#0a1420" font-size="20" font-weight="800">'+d.flavor+'</text></svg>';
 return s;}
function val(id){const e=el("in-"+id);return e.type==="number"?parseFloat(e.value):e.value;}
function buildReq(){return {batch_ml:val("batch_ml"),style:val("style"),flavor:val("flavor"),scoop_ml:val("scoop_ml")};}
async function load(){try{const r=await fetch("/api/demo");data=await r.json();render();}catch(e){}}
el("run").addEventListener("click",async function(){
 try{const r=await fetch("/api/churn",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(buildReq())});
  const j=await r.json(); if(!r.ok)throw new Error(j.error||"bad"); data=j; render(); el("msg").textContent=I18N[lang].ok;}
 catch(e){el("msg").textContent=I18N[lang].err;}});
document.querySelectorAll("[data-lang]").forEach(b=>b.addEventListener("click",function(){lang=b.dataset.lang;localStorage.setItem("ara1931-lang",lang);apply();}));
apply(); load();
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1931 Ice Cream Churn Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("");
        let path = line.next().unwrap_or("/");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara1931\",\"porta\":{}}}", PORT)),
            ("GET", "/api/demo") => {
                let c = plan_churn(&demo_request()).expect("demo");
                respond(&mut stream, 200, "application/json", &churn_json(&c).to_json())
            }
            ("POST", "/api/churn") => match json::parse(body).and_then(|v| plan_churn(&v)) {
                Ok(c) => respond(&mut stream, 200, "application/json", &churn_json(&c).to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}
