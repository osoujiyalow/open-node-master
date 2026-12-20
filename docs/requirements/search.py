"""Create a standalone Japanese search view from the catalogue and a URL list."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parent
data = json.loads((root / "feature-list.json").read_text(encoding="utf8"))
domains = {entry["code"]: entry for entry in data["domains"]}
refs = json.loads((root.parent / "research/labview/detail-sources.json").read_text(encoding="utf8"))
rows = []
for item in data["features"]:
    d = domains[item["id"].split("-")[0]]
    rows.append([item["id"], d["domain"], item["name"], d["priority"], item["status"],
                 item.get("acceptance", "分野の代表試験　" + d["acceptance_example"]),
                 item.get("interface"), item.get("failure"), refs.get(item["id"])])
prefix = "https://www.ni.com/docs/en-US/bundle/"
pages = [s[len(prefix):] for s in Path(sys.argv[1]).read_text(encoding="utf8").splitlines()
         if s.startswith(prefix)]
payload = json.dumps([rows, pages], ensure_ascii=False).replace("<", r"\u003c")
page = """<!doctype html><html lang="ja"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ONM 機能調査</title>
<style>body{margin:4vw auto;width:92%;max-width:1180px;font:15px/1.7 system-ui;color:#182e40;background:#f6f9fb}
h1{font-size:24px}input,select,button{font:inherit;background:white;border:1px solid #b6c8d1;border-radius:6px;padding:8px;margin:3px}input{width:min(460px,80%)}
article{padding:14px 16px;background:white;border-bottom:1px solid #dae5ec;overflow-wrap:anywhere}strong,a{color:#006d69}small{display:block;color:#52687b}button{cursor:pointer}details{padding:12px 16px;border-bottom:1px solid #dae5ec;background:white}
summary{cursor:pointer;color:#124842;font-weight:600}details[open]{border-left:3px solid #138075}
details p{margin:8px 0}b{display:inline-block;min-width:7em;color:#13645c}
a{overflow-wrap:anywhere}button:focus-visible,summary:focus-visible{outline:2px solid #138075}
</style>
<h1>ONM　機能調査</h1><select id="mode"><option>実装候補</option><option>NI 公開資料の参照先</option><option>個別仕様あり</option><option>個別仕様未作成</option><option>第3回の追加仕様</option><option>第4回の追加仕様</option></select>
<input type="search" id="term" placeholder="例　完了待機、ARR、P0、英語のURL語句">
<div id="count"></div><section></section><button>さらに表示</button>
<script>
const [items,urls]=PAYLOAD, mode=document.querySelector('select'),term=document.querySelector('input'),more=document.querySelector('button'),list=document.querySelector('section');
let limit=60;
function render(){
 const words=term.value.trim().toLowerCase().split(/\\s+/), docs=mode.selectedIndex===1;
 const thirdBatch=x=>x[6] && /^(TYP|NUM|LOG|ARR|STR|SUB)-/.test(x[0]) && x[0]!=='ARR-003';
 const fourthBatch=x=>x[6] && /^(IDE|UI|ED|IO|MAT|SIG|IMG|NET|EXT|OBJ|DBG|PERF|BLD|RT|FPGA|ADD|DEV|ONM)-/.test(x[0]);
 const filters=[null,null,x=>!!x[6],x=>!x[6],thirdBatch,fourthBatch];
 const filter=filters[mode.selectedIndex];
 const pool=docs?urls:filter?items.filter(filter):items;
 const found=pool.filter(x=>words.every(w=>(docs?x:x.slice(0,8).join(' ')).toLowerCase().includes(w)));
 document.querySelector('#count').textContent=found.length+' 件　'+(docs?'版未照合の参照先を含む。URLをクリックすると公式資料を開きます。':'項目を開くと試験条件を確認できます。要求仕様の実装試験は未実施です。');
 list.replaceChildren();
 for(const x of found.slice(0,limit)){
 const el=document.createElement(docs?'article':'details');
 function append(tag,label,value){
   const child=document.createElement(tag);
   if(label){const b=document.createElement('b');b.textContent=label;child.append(b)}
   child.append(value);el.append(child);return child
 }
 function link(url,title){
   const a=append('a','',title);a.href=url;a.target='_blank';a.rel='noopener noreferrer'
 }
 if(docs)link('https://www.ni.com/docs/en-US/bundle/'+x,x);
 else{
   append('summary','',x.slice(0,5).join('　')+(x[6]?'　｜ 個別仕様':''));
   if(x[6]){
     append('p','入出力',x[6]);append('p','異常・境界',x[7]);append('p','合格条件',x[5]);
     if(x[8])link(x[8],'NI 関連資料を開く');else append('small','','ONM独自仕様・比較資料はフェーズ1.6を参照')
   }else append('p','',x[5]);
 }
 list.append(el)}
 more.hidden=found.length<=limit
}
mode.onchange=()=>{term.value='';limit=60;render()};term.oninput=()=>{limit=60;render()};more.onclick=()=>{limit+=60;render()};render();
</script></html>"""
with Path(sys.argv[2]).open("x", encoding="utf8") as output:
    output.write(page.replace("PAYLOAD", payload))
print(len(rows), len(pages))
