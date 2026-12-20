"""Create a standalone Japanese search view from the catalogue and a URL list."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parent
data = json.loads((root / "feature-list.json").read_text(encoding="utf8"))
domains = {entry["code"]: entry for entry in data["domains"]}
rows = []
for item in data["features"]:
    d = domains[item["id"].split("-")[0]]
    rows.append([item["id"], d["domain"], item["name"], d["priority"], item["status"],
                 item.get("acceptance", "分野の代表試験　" + d["acceptance_example"])])
prefix = "https://www.ni.com/docs/en-US/bundle/"
pages = [s[len(prefix):] for s in Path(sys.argv[1]).read_text(encoding="utf8").splitlines()
         if s.startswith(prefix)]
payload = json.dumps([rows, pages], ensure_ascii=False).replace("<", r"\u003c")
page = """<!doctype html><html lang="ja"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ONM 機能調査</title>
<style>body{margin:4vw auto;width:92%;max-width:1180px;font:15px/1.7 system-ui;color:#182e40;background:#f6f9fb}
h1{font-size:24px}input,select,button{font:inherit;background:white;border:1px solid #b6c8d1;border-radius:6px;padding:8px;margin:3px}input{width:min(460px,80%)}
article{padding:14px 16px;background:white;border-bottom:1px solid #dae5ec;overflow-wrap:anywhere}strong,a{color:#006d69}small{display:block;color:#52687b}button{cursor:pointer}</style>
<h1>ONM　機能調査</h1><select id="mode"><option>実装候補</option><option>NI 公開資料の参照先</option></select>
<input type="search" id="term" placeholder="例　完了待機、ARR、P0、英語のURL語句">
<div id="count"></div><section></section><button>さらに表示</button>
<script>
const [items,urls]=PAYLOAD, mode=document.querySelector('select'),term=document.querySelector('input'),more=document.querySelector('button'),list=document.querySelector('section');
let limit=60;
function render(){
 const words=term.value.trim().toLowerCase().split(/\\s+/), docs=mode.selectedIndex===1;
 const found=(docs?urls:items).filter(x=>words.every(w=>String(x).toLowerCase().includes(w)));
 document.querySelector('#count').textContent=found.length+' 件　'+(docs?'版未照合の参照先を含む。URLをクリックすると公式資料を開きます。':'分野の優先度は仮案。試作ありは動作保証を意味しません。');
 list.replaceChildren();
 for(const x of found.slice(0,limit)){
 const el=document.createElement('article'),title=document.createElement(docs?'a':'strong');
 if(docs){title.href='https://www.ni.com/docs/en-US/bundle/'+x;title.textContent=x;title.target='_blank';title.rel='noopener noreferrer'}
 else{title.textContent=x.slice(0,5).join('　')}
 el.append(title);if(!docs){const note=document.createElement('small');note.textContent=x[5];el.append(note)}
 list.append(el)}
 more.hidden=found.length<=limit
}
mode.onchange=()=>{term.value='';limit=60;render()};term.oninput=()=>{limit=60;render()};more.onclick=()=>{limit+=60;render()};render();
</script></html>"""
with Path(sys.argv[2]).open("x", encoding="utf8") as output:
    output.write(page.replace("PAYLOAD", payload))
print(len(rows), len(pages))
