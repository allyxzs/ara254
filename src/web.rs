//! Página web do ARA 254 — preto/verde-lima, anel da meta + extrato.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 254 · Vaquinhas Transparentes</title>
<style>
:root{--bg:#050807;--vidro:rgba(20,36,15,.55);--borda:rgba(163,230,53,.25);
--texto:#f7fee7;--muted:#a3b18a;--lima:#a3e635;--verde:#65a30d}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:var(--texto);
background:radial-gradient(820px 460px at 90% -10%,#1a2e05 0,transparent 60%),
radial-gradient(640px 400px at -10% 110%,#14240f 0,transparent 55%),var(--bg);min-height:100vh}
main{max-width:1120px;margin:0 auto;padding:28px 20px 48px}
h1{margin:0;font-size:34px;letter-spacing:-.5px}h1 span{color:var(--lima)}
.sub{color:var(--muted);margin:6px 0 0}
.grade{display:grid;grid-template-columns:340px 1fr;gap:16px;margin-top:24px;align-items:start}
@media(max-width:820px){.grade{grid-template-columns:1fr}}
.cartao{background:var(--vidro);border:1px solid var(--borda);border-radius:22px;padding:20px;
backdrop-filter:blur(10px);box-shadow:0 18px 40px rgba(0,0,0,.45)}
.anel{width:210px;height:210px;border-radius:50%;margin:8px auto;display:grid;place-items:center;
background:conic-gradient(var(--lima) calc(var(--pct)*1%),#14240f 0)}
.anel div{width:162px;height:162px;border-radius:50%;background:#0a1206;display:grid;
place-items:center;text-align:center}
.anel b{font-size:44px;line-height:1}.anel small{color:var(--muted)}
.linha{display:flex;justify-content:space-between;padding:9px 0;border-bottom:1px dashed var(--borda)}
.linha:last-child{border-bottom:0}.linha b{font-size:18px}
.pilulas{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
.pilula{padding:6px 13px;border-radius:999px;border:1px solid var(--borda);font-size:13px;
background:rgba(163,230,53,.08)}
.pilula.ok{background:var(--lima);color:#1a2e05;font-weight:800;border-color:transparent}
table{width:100%;border-collapse:collapse;font-size:14px}
th{text-align:left;color:var(--muted);font-weight:600;padding:8px 6px}
td{padding:9px 6px;border-top:1px solid rgba(163,230,53,.14)}
.positivo{color:var(--lima);font-weight:700}.negativo{color:#fca5a5;font-weight:700}
.alerta{background:rgba(252,165,165,.1);border:1px solid rgba(252,165,165,.35);
border-radius:14px;padding:10px 14px;margin-top:10px;font-size:14px}
textarea{width:100%;min-height:100px;border-radius:14px;border:1px solid var(--borda);
background:rgba(5,8,7,.65);color:var(--texto);padding:12px;font-family:ui-monospace,monospace}
.acao{background:var(--lima);color:#1a2e05;border:0;border-radius:999px;padding:10px 20px;
font-weight:800;cursor:pointer;margin-top:10px}
.aviso{color:var(--muted);font-size:13px;margin-top:18px}
</style></head><body><main>
<h1>ARA 254 · Vaquinhas <span>Transparentes</span></h1>
<p class="sub" id="titulo">Arrecadação entre amigos com prestação de contas.</p>
<section class="grade">
 <article class="cartao">
  <div class="anel" id="anel"><div><div><b id="pct">–</b><br><small>da meta</small></div></div></div>
  <div class="linha"><span>Meta</span><b id="meta">–</b></div>
  <div class="linha"><span>Arrecadado</span><b id="arrecadado">–</b></div>
  <div class="linha"><span>Gasto</span><b id="gasto">–</b></div>
  <div class="linha"><span>Saldo</span><b id="saldo">–</b></div>
  <div class="linha"><span>Falta</span><b id="falta">–</b></div>
  <div class="linha"><span>Cota sugerida</span><b id="cota">–</b></div>
  <div class="pilulas" id="cotas"></div>
 </article>
 <article class="cartao">
  <h2 style="margin-top:0">Extrato</h2>
  <table><thead><tr><th>Quando</th><th>Lançamento</th><th>Valor</th><th>Saldo</th></tr></thead>
  <tbody id="extrato"></tbody></table>
  <div id="alertas"></div>
 </article>
</section>
<section class="cartao" style="margin-top:16px"><h2 style="margin-top:0">Prestar contas da sua vaquinha</h2>
<p class="sub">Cole o JSONL (linha de meta + contribuições/despesas) — análise só nesta máquina.</p>
<textarea id="entrada" aria-label="JSONL da vaquinha"></textarea>
<button class="acao" id="analisar">Analisar localmente</button>
<p class="aviso" id="recado"></p></section>
<p class="aviso">Local e privado em 127.0.0.1:2540 · sem rede externa · segredos mascarados.
<b>Não processa dinheiro</b>: só organiza e presta contas — o pagamento continua onde vocês já fazem.</p>
</main><script>
const reais=c=>(c<0?"-":"")+"R$ "+(Math.abs(c)/100).toFixed(2).replace(".",",");
function render(r){
 document.getElementById("titulo").textContent=r.titulo+" · prazo "+(r.prazo||"—");
 document.getElementById("anel").style.setProperty("--pct",Math.min(100,r.percentual_meta));
 document.getElementById("pct").textContent=r.percentual_meta.toFixed(1).replace(".",",")+"%";
 for(const id of ["meta","arrecadado","gasto","saldo","falta"])
  document.getElementById(id).textContent=reais(r[id+"_centavos"]);
 document.getElementById("cota").textContent=reais(r.cota_sugerida_centavos);
 document.getElementById("cotas").innerHTML=r.cotas.map(c=>
  `<span class="pilula ${c.quitada?"ok":""}">${c.nome} · ${reais(c.contribuido_centavos)}${c.quitada?" ✓":" · falta "+reais(c.falta_centavos)}</span>`).join("");
 document.getElementById("extrato").innerHTML=r.extrato.map(l=>{
  const sinal=l.tipo==="contribuicao"?1:-1;
  return `<tr><td>${l.quando}</td><td><b>${l.nome}</b><br><small>${l.descricao}${l.tipo==="despesa"?(l.comprovante?" · com comprovante":" · SEM comprovante"):""}</small></td>
  <td class="${sinal>0?"positivo":"negativo"}">${sinal>0?"+":"−"} ${reais(l.valor_centavos)}</td>
  <td>${reais(l.saldo_apos_centavos)}</td></tr>`}).join("");
 document.getElementById("alertas").innerHTML=r.alertas.map(a=>`<div class="alerta">${a}</div>`).join("");
}
fetch("/api/demo").then(r=>r.json()).then(render);
document.getElementById("analisar").onclick=async()=>{
 const recado=document.getElementById("recado");
 try{const r=await fetch("/api/analisar",{method:"POST",body:document.getElementById("entrada").value});
  const d=await r.json();if(!r.ok)throw new Error(d.erro||r.status);
  render(d);recado.textContent="Prestação de contas local concluída.";}
 catch(e){recado.textContent="Não deu: "+e.message;}};
</script></body></html>
"##;
