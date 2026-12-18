//! Local HTTP server: 127.0.0.1 only, std TcpListener, no external crates.
use crate::json;
use crate::nucleo::{demo_input, guide, result_json, GuideInput};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19470;
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Manioc and Cassava Guide · ara1947</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 520px at 88% -10%,#facc1533,transparent),radial-gradient(700px 420px at -10% 90%,#a3e63522,transparent),#0b0f17;color:#e8edf5;min-height:100vh}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}h1{font-size:clamp(25px,4.2vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#facc15}.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px);max-width:720px}.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}.langs button.on{background:#facc15;color:#0b0f17}main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}.card{background:linear-gradient(160deg,#16202fee,#101826ee);border:1px solid #26344c;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#facc15;font-weight:800;margin:8px 0 0;font-size:17px}.form{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.05em}input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}input[type=checkbox]{width:26px;height:26px;accent-color:#facc15}.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}button.go{background:#facc15;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}button.ghost{background:transparent;color:#facc15;border:1.5px solid #facc15;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}.note{margin-top:16px;background:#facc1514;border:1px solid #facc1555;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(165px,1fr));gap:12px}.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px;overflow-wrap:anywhere}.stat b{display:block;font-size:23px;color:#facc15}.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.05em;font-weight:700}.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}.wrap{display:grid;grid-template-columns:minmax(260px,5fr) minmax(240px,4fr);gap:20px}.hero{order:2;border-radius:10px}.card{border-radius:10px;border-left:6px solid #facc15}@media(max-width:760px){.wrap{grid-template-columns:1fr}.hero{order:0}}
</style></head><body>
<header><div><h1><span class="num">ara1947</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 320 230" width="320" height="230" role="img" aria-label="manioc press"><path d="M70 18 h180 M70 18 v150 M250 18 v150" stroke="#facc15" stroke-width="9" stroke-linecap="round"/><path d="M104 44 l112 34 M216 44 l-112 34 M104 84 l112 34 M216 84 l-112 34" stroke="#a3e635" stroke-width="6" opacity=".85"/><rect x="100" y="40" width="120" height="84" rx="14" fill="#171408" stroke="#facc15" stroke-width="4"/><path d="M160 124 v34" stroke="#facc15" stroke-width="6"/><path d="M146 158 q14 18 0 30 q-14-12 0-30 M176 158 q14 18 0 30 q-14-12 0-30" fill="#facc15"/><ellipse cx="160" cy="206" rx="72" ry="14" fill="#facc15" opacity=".5"/><path d="M40 196 q-24-40 6-74 q10 44-6 74 M282 196 q24-40-6-74 q-10 44 6 74" fill="#a3e635" opacity=".8"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px;border-radius:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Manioc and Cassava Guide", "subtitle": "Cassava flour, tucupi and manioc preparations, pressed with respect.", "hero": "The tipiti press squeezes the root", "run": "Press the guide", "result": "Press report", "note": "SAFETY: raw bitter cassava (mandioca brava) is toxic. Tucupi and maniçoba only become food after long traditional boiling. This guide never replaces local knowledge or official guidance.", "demo": "Load demo", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_preparation": "Preparation", "f_roots_kg": "Roots (kg)", "opt_farinha": "Farinha (toasted flour)", "opt_tucupi": "Tucupi", "opt_tapioca_goma": "Tapioca gum", "opt_beiju": "Beiju", "opt_manicoba": "Maniçoba", "opt_polvilho_azedo": "Sour starch", "opt_farofa": "Farofa", "r_preparation": "Preparation", "r_roots_kg": "Roots (kg)", "r_main_yield": "Main yield", "r_yield_unit": "Unit", "r_water_l": "Water (L)", "r_time_h": "Time (h)", "r_boil_min": "Minimum boil (min)", "r_steps": "Steps", "r_warnings": "Warnings", "w_bitter_raw_toxic": "Raw bitter cassava and its juice are toxic; never taste before full traditional processing.", "w_long_boil": "Long boiling is mandatory here; under-boiled tucupi/maniçoba is dangerous.", "w_press_well": "Press and toast thoroughly; damp flour spoils and can retain toxins.", "w_learn_locally": "Learn this preparation with experienced local people; this app is not a safety certification."}, "pt": {"title": "Manioc and Cassava Guide", "subtitle": "Farinha de mandioca, tucupi e preparos de mandioca, prensados com respeito.", "hero": "O tipiti prensa a raiz", "run": "Prensar o guia", "result": "Relatório da prensa", "note": "SEGURANÇA: mandioca brava crua é tóxica. Tucupi e maniçoba só viram comida após fervura longa tradicional. Este guia nunca substitui saber local nem orientação oficial.", "demo": "Carregar demo", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_preparation": "Preparo", "f_roots_kg": "Raízes (kg)", "opt_farinha": "Farinha", "opt_tucupi": "Tucupi", "opt_tapioca_goma": "Goma de tapioca", "opt_beiju": "Beiju", "opt_manicoba": "Maniçoba", "opt_polvilho_azedo": "Polvilho azedo", "opt_farofa": "Farofa", "r_preparation": "Preparo", "r_roots_kg": "Raízes (kg)", "r_main_yield": "Rendimento principal", "r_yield_unit": "Unidade", "r_water_l": "Água (L)", "r_time_h": "Tempo (h)", "r_boil_min": "Fervura mínima (min)", "r_steps": "Etapas", "r_warnings": "Alertas", "w_bitter_raw_toxic": "Mandioca brava crua e seu suco são tóxicos; nunca prove antes do processo tradicional completo.", "w_long_boil": "Fervura longa é obrigatória aqui; tucupi/maniçoba mal fervidos são perigosos.", "w_press_well": "Prense e torre bem; farinha úmida estraga e pode reter toxinas.", "w_learn_locally": "Aprenda este preparo com pessoas locais experientes; este app não é certificação de segurança."}, "es": {"title": "Manioc and Cassava Guide", "subtitle": "Harina de yuca, tucupi y preparaciones de yuca, prensados con respeto.", "hero": "El tipiti prensa la raíz", "run": "Prensar la guía", "result": "Informe de la prensa", "note": "SEGURIDAD: la yuca amarga cruda es tóxica. El tucupi y la maniçoba solo son comida tras larga ebullición tradicional. Esta guía nunca reemplaza el saber local ni la orientación oficial.", "demo": "Cargar demo", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_preparation": "Preparación", "f_roots_kg": "Raíces (kg)", "opt_farinha": "Harina tostada", "opt_tucupi": "Tucupi", "opt_tapioca_goma": "Goma de tapioca", "opt_beiju": "Beiju", "opt_manicoba": "Maniçoba", "opt_polvilho_azedo": "Almidón agrio", "opt_farofa": "Farofa", "r_preparation": "Preparación", "r_roots_kg": "Raíces (kg)", "r_main_yield": "Rendimiento principal", "r_yield_unit": "Unidad", "r_water_l": "Agua (L)", "r_time_h": "Tiempo (h)", "r_boil_min": "Ebullición mínima (min)", "r_steps": "Pasos", "r_warnings": "Avisos", "w_bitter_raw_toxic": "La yuca amarga cruda y su jugo son tóxicos; nunca pruebes antes del proceso tradicional completo.", "w_long_boil": "La ebullición larga es obligatoria aquí; tucupi/maniçoba mal hervidos son peligrosos.", "w_press_well": "Prensa y tuesta bien; la harina húmeda se daña y puede retener toxinas.", "w_learn_locally": "Aprende esta preparación con gente local experta; esta app no es certificación de seguridad."}};
var FIELDS=[{"id": "preparation", "type": "select", "options": ["farinha", "tucupi", "tapioca_goma", "beiju", "manicoba", "polvilho_azedo", "farofa"], "default": "tucupi"}, {"id": "roots_kg", "type": "number", "options": null, "default": 10}];
var lang=localStorage.getItem("ara1947-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
      inp.value=fd.default;
    }else if(fd.type==="checkbox"){inp=document.createElement("input");inp.type="checkbox";inp.checked=!!fd.default;
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";inp.value=fd.default;}
    inp.id="in-"+fd.id;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);
    if(el)vals[fd.id]=fd.type==="checkbox"?el.checked:el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined){var el=document.getElementById("in-"+fd.id);
    if(fd.type==="checkbox")el.checked=vals[fd.id];else el.value=vals[fd.id];}});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){
    if(x&&typeof x==="object")return Object.keys(x).map(function(k){return k.replace(/_/g," ")+": "+x[k];}).join(", ");
    return t("w_"+x)!==("w_"+x)?t("w_"+x):String(x).replace(/_/g," ");}).join(" · ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);
    p[fd.id]=fd.type==="select"?el.value:(fd.type==="checkbox"?el.checked:Number(el.value));});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/guide",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1947-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code, status, ctype, body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn handle(listener: &TcpListener) -> std::io::Result<()> {
    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 { continue; }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let (method, path) = (parts.first().copied().unwrap_or(""),
                              parts.get(1).copied().unwrap_or(""));
        let mut content_length = 0usize;
        loop {
            let mut h = String::new();
            if reader.read_line(&mut h)? == 0 || h == "\r\n" || h == "\n" { break; }
            if let Some(v) = h.to_lowercase().strip_prefix("content-length:") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
        let mut body = vec![0u8; content_length];
        if content_length > 0 { reader.read_exact(&mut body)?; }
        let body = String::from_utf8_lossy(&body).to_string();
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => {
                let port = listener.local_addr().map(|a| a.port()).unwrap_or(PORT);
                respond(&mut stream, 200, "application/json; charset=utf-8",
                    &format!("{{\"ok\":true,\"agente\":\"ara1947\",\"porta\":{}}}", port));
            }
            ("GET", "/api/demo") => match guide(&demo_input()) {
                Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
                Err(e) => respond(&mut stream, 400, "application/json", &format!("{{\"error\":\"{}\"}}", e)),
            },
            ("POST", "/api/guide") => {
                let input = GuideInput {
                    preparation: json::get_string(&body, "preparation").unwrap_or_default(),
                    roots_kg: json::get_number(&body, "roots_kg").unwrap_or(0.0),
                };
                match guide(&input) {
                    Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
                    Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                        &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
                }
            }
            _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
        }
    }
    Ok(())
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ara1947 http://127.0.0.1:{}", listener.local_addr()?.port());
    handle(&listener)
}
