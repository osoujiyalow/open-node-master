"use strict";
const bridgeBox=document.createElement("dialog");
bridgeBox.id="bridgeBox";
document.body.appendChild(bridgeBox);
let bridgeRevision=0;
bridgeBox.onclose=()=>{bridgeRevision++};
$("bridgeOpen").onclick=()=>{
  bridgeBox.innerHTML=`
  <div class="row"><h2>${t("計測データの移行","Measurement bridge")}</h2>
  <button id="bridgeClose">${t("閉じる","Close")}</button></div>
  <p>${t("UTF-8 の CSV・TSV と、この画面から作成した ONM に対応。選択したファイルは端末内で処理します。","Choose UTF-8 CSV, TSV or a Bridge ONM project. Files stay on this device.")}</p>
  <div class="row"><button id="bridgeBrowse">${t("ファイルを選択","Choose files")}</button>
  <input id="bridgeFile" type="file" multiple hidden>
  <button id="bridgeSample">${t("日本語の例を試す","Try sample")}</button>
  <button id="bridgeCurrent">${t("現在の配線図を確認","Inspect current project")}</button></div>
  <p><small>time_s, 電圧 [mV], 温度 [°C]　 /　task,channel,index,time_ms,value,unit</small></p>
  <small>${t("移行調査には機能名を1行ずつ記入した .nodes.txt も選べます。","Include a .nodes.txt file with one function name per line to find migration candidates.")}</small>
  <div id="bridgeList"></div>
  <output id="bridgeStatus" role="status"></output>
  <div id="bridgePreview"></div>
  <div class="row">
  <button id="bridgeLoad" class="primary">${t("新しい配線図で開く","Open as new diagram")}</button>
  <button id="bridgeCsv">CSV ↓</button><button id="bridgeTsv">TSV ↓</button>
  <button id="bridgeReport">${t("移行レポート","Migration report")} ↓</button></div>`;
  const status=$("bridgeStatus"),preview=$("bridgePreview"),list=$("bridgeList");
  const controls=["bridgeLoad","bridgeCsv","bridgeTsv"];
  let selectedSource,report=[];
  const busy=(value)=>controls.forEach(id=>$(id).disabled=value);
  busy(true);
  $("bridgeReport").disabled=true;
  $("bridgeClose").onclick=()=>bridgeBox.close();
  $("bridgeBrowse").onclick=()=>$("bridgeFile").click();
  $("bridgeReport").onclick=()=>downloadBytes(new TextEncoder().encode(str(report)),"migration.json");
  function select(source){
    selectedSource=source;
    preview.replaceChildren();
    status.textContent=source.name;
    busy(false);
    const table=el(preview,"table"),head=el(table,"tr");
    for(const text of [t("タスク","Task"),t("端子","Channel"),t("単位","Unit"),t("型","Type"),t("点数","Count"),"t₀ (ms)","Δt (ms)","UTC"])
      el(head,"th",text);
    for(const c of source.channels){
      const row=el(table,"tr");
      for(const key of ["task","channel","unit","dtype","count","first_ms","interval_ms","start_utc"])
        el(row,"td",String(c[key]??"—"));
    }
  }
  async function convert(source,target){
    return requestDocument(await source.file.arrayBuffer(),{bridge:source.format,target});
  }
  async function inspect(files){
    const revision=++bridgeRevision;
    busy(true);$("bridgeReport").disabled=true;
    list.replaceChildren();preview.replaceChildren();report=[];selectedSource=null;
    if(files.length>32){status.textContent=t("一度に32ファイルまで","Up to 32 files");return;}
    status.textContent=t("検査中…","Inspecting…");
    for(const file of files){
      const format=file.name.split(".").pop().toLowerCase(),name=file.name;
      const record={name,format};
      try{
        if(name.toLowerCase().endsWith(".nodes.txt")){
          if(file.size>65536)throw Error("> 64 KiB");
          const text=new TextDecoder("utf-8",{fatal:true}).decode(await file.arrayBuffer());
          if(revision!==bridgeRevision)return;
          const lines=text.split(/\r?\n/).map(s=>s.trim()).filter(Boolean);
          if(!lines.length||lines.length>512)throw Error(t("機能名は1〜512行です","Expected 1–512 names"));
          const key=s=>s.normalize("NFKC").toLowerCase();
          record.functions=lines.map(input=>{
            const hits=[...items].filter(([id,item])=>[id,item.ja,item.eng].some(v=>key(v)===key(input)));
            const candidates=hits.map(([id])=>id);
            return {input,candidates,status:candidates.length?"candidate":"manual"};
          });
          record.status="inventory";
          const details=el(list,"details");
          details.open=true;
          el(details,"summary",name+" · "+t("名称による候補。動作の確認が必要です","Name matches only. Verify behavior."));
          for(const fn of record.functions)el(details,"div",fn.input+" → "+(fn.candidates.join(", ")||t("手動移植","Manual review")));
          report.push(record);
          continue;
        }
        if(format==="tdms")throw Error(t("tools/onm_tdms.py で CSV に変換してください","Convert with tools/onm_tdms.py"));
        if(["vi","lvproj","lvlib","ctl"].includes(format))
          throw Error(t("直接変換対象外。計測値を CSV・TSV に書き出し、処理は手動で移植してください。","Export measurements to CSV or TSV and recreate logic manually."));
        if(!["csv","tsv","onm"].includes(format))throw Error(t("未対応形式","Unsupported format"));
        if(file.size>8388608)throw Error("> 8 MiB");
        const source={name,format,file};
        const info=await convert(source,"inspect");
        if(revision!==bridgeRevision)return;
        record.channels=source.channels=info.channels;
        record.status="ready";
        button(list,"✓ "+name,()=>select(source));
        if(!selectedSource)select(source);
      }catch(e){
        if(revision!==bridgeRevision)return;
        record.status="review";record.reason=e.message;
        el(list,"div",name+" · "+e.message,"bridgeIssue");
      }
      report.push(record);
    }
    if(!selectedSource)status.textContent=t("変換できるデータがありません","No convertible data");
    $("bridgeReport").disabled=!report.length;
  }
  $("bridgeFile").onchange=e=>{
    const files=Array.from(e.target.files);e.target.value="";
    if(files.length)inspect(files);
  };
  $("bridgeSample").onclick=()=>inspect([new File(["time_s\t電圧 [mV]\t温度 [°C]\n0\t1\t23.1\n0.5\t2\t23.3\n1\t3\t23.4\n"],"測定.tsv")]);
  $("bridgeCurrent").onclick=()=>inspect([new File([str(project)],name+".onm")]);
  for(const [index,target] of ["onm","csv","tsv"].entries()){
    $(controls[index]).onclick=async()=>{
      const revision=bridgeRevision,source=selectedSource;busy(true);
      try{
        const {document:doc}=await convert(source,target);
        if(revision!==bridgeRevision||source!==selectedSource)return;
        const base=source.name.replace(/\.[^.]+$/,"");
        if(target==="onm"){
          if(!replaceOK())return;
          bridgeBox.close();
          load(JSON.parse(doc),base+"-bridge");
          dirty=true;scheduleRecovery();
        }else downloadBytes(new TextEncoder().encode(doc),base+"-bridge."+target);
      }catch(e){if(revision===bridgeRevision)status.textContent=e.message;}
      finally{if(revision===bridgeRevision)busy(false);}
    };
  }
  bridgeBox.showModal();
};
