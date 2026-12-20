// Acquisition lives in a detached worker. Only explicit insertion changes a project.
const daqDialog = document.createElement("dialog");
daqDialog.id = "daqDialog";
document.body.appendChild(daqDialog);
const daqPresets = {
  analog:["アナログ入力 · 2 ch","Analog input · 2 ch"],
  digital:["デジタル入力 · 再トリガ","Digital input · retrigger"],
  digital_out:["デジタル出力","Digital output"],
  counter:["エッジ計数","Edge counter"],
  pulse:["パルス出力","Pulse output"],
  continuous:["連続収録 · 時間指定","Continuous · timed window"],
  timeout:["アナログ出力 · 期限切れ","Analog output · timeout"],
};
let daqSession=0;
daqDialog.onclose=()=>{daqSession++};
$("daqOpen").onclick=()=>{
  const session=++daqSession, owner=project;
  daqDialog.innerHTML=`
    <div class="row"><h2>${t("計測ワークベンチ","Acquisition workbench")}</h2>
    <span class="daqBadge">mock0 · ${t("模擬機器","Simulator")}</span>
    <button id="daqClose">${t("閉じる","Close")}</button></div>
    <div class="daqGrid"><section>
    <label>${t("計測例","Preset")}<select id="daqPreset"></select></label>
    <label>${t("標本周波数","Sample rate")} (Hz)<input type="number" min="1" max="100000" id="daqHz"></label>
    <label>${t("期限","Deadline")} (ms)<input type="number" min="1" max="60000" id="daqMs"></label>
    <details><summary>${t("端子・標本数・トリガ設定","Channels, samples & triggers")} · JSON</summary>
    <textarea id="daqPlan" spellcheck="false" aria-label="DAQ JSON"></textarea></details>
    <button id="daqRun">${t("模擬収録を実行","Run simulation")}</button>
    </section><section><small>${t("仮想時計を使用します。実機への接続や送信は行いません。","Virtual clock. No device connections or transmissions.")}</small>
    <canvas id="daqChart" width="1080" height="450"></canvas>
    <output id="daqStatus" role="status"></output><small id="daqHistory"></small>
    <div class="row"><button id="daqSave">${t("収録結果を保存","Save recording")} · JSON</button>
    <button id="daqInsert">${t("配列をメインに挿入","Insert arrays into Main")}</button></div>
    </section></div>`;
  const preset=$("daqPreset"),plan=$("daqPlan"),rate=$("daqHz"),ms=$("daqMs"),
    run=$("daqRun"),save=$("daqSave"),insert=$("daqInsert"),status=$("daqStatus");
  let result,revision=0;
  for(const [id,names] of Object.entries(daqPresets)) preset.add(new Option(t(...names),id));
  function clear(){
    revision++;
    save.disabled=insert.disabled=true;
    result=null;
    status.dataset.error="false";
    status.textContent=t("設定を確認して収録してください。","Check settings and run the simulation.");
    $("daqHistory").textContent="";
    daqPlot();
  }
  preset.onchange=()=>{
    const {hz,deadline_ms,...spec}=daqPlans[preset.value];
    rate.value=hz;ms.value=deadline_ms;
    plan.value=JSON.stringify(spec,null,2);
    clear();
  };
  preset.onchange();
  plan.oninput=rate.oninput=ms.oninput=clear;
  $("daqClose").onclick=()=>daqDialog.close();
  run.onclick=async()=>{
    clear();
    const request=revision;
    run.disabled=true;
    try{
      // Rust checks duplicate keys, including collisions with the two form fields.
      const raw=plan.value.trim();
      if(!raw.startsWith("{")||!raw.endsWith("}")) throw Error(t("JSON オブジェクトが必要です","Expected a JSON object"));
      const input='{"hz":'+JSON.stringify(rate.valueAsNumber)+',"deadline_ms":'+JSON.stringify(ms.valueAsNumber)+','+raw.slice(1);
      const data=await requestDocument(new TextEncoder().encode(input).buffer,{daq:true});
      if(request!==revision||session!==daqSession)return;
      const labels={complete:t("完了","Complete"),window_end:t("指定時間で停止","Window ended"),timeout:t("期限切れ・未完了","Timeout · incomplete"),overflow:t("バッファ超過","Buffer overflow")};
      const ok=["complete","window_end"].includes(data.status);
      status.dataset.error=String(!ok);
      status.textContent=labels[data.status]+" · "+data.rows.length+" / "+data.capacity+" "+t("標本 / ch","samples / ch")+" · "+data.elapsed_ms+" ms";
      const states={ready:"準備",armed:"トリガ待ち",running:"収録中",complete:"完了",stopped:"停止",released:"解放"};
      $("daqHistory").textContent=data.history.map(s=>t(states[s],s)).join(" → ")+" · "+t("無視した信号 ","Ignored edges ")+data.ignored;
      daqPlot(data);
      result={...data,plan:JSON.parse(input)};
      save.disabled=false;
      insert.disabled=!ok||!data.rows.length;
    }catch(e){
      if(request===revision&&session===daqSession){status.dataset.error="true";status.textContent=e.message;}
    }finally{run.disabled=false;}
  };
  save.onclick=()=>downloadBytes(new TextEncoder().encode(JSON.stringify(result)),"mock0-"+result.status+".json");
  insert.onclick=()=>{
    if(!result||owner!==project||composing||insert.disabled)return;
    if(project.graph.nodes.length+2*result.channels.length>1024){status.textContent=t("ノード数の上限です","Node limit reached");return;}
    change(()=>{
      scope=0; resetFrames();
      const pos=positions();
      const y=Math.max(0,...[...pos.values()].map(p=>p.y+150));
      selected=new Set();
      result.channels.forEach((channel,i)=>{
        const id=uid("daq"),label=channel+" · "+result.unit+" · "+result.hz+" Hz";
        nodes().push({id,label,op:{constant:result.rows.map(row=>row[i])},inputs:[]});
        const out=uid("display");
        nodes().push({id:out,label,op:"display",inputs:[id]});
        pos.set(id,{x:50,y:y+i*140});pos.set(out,{x:350,y:y+i*140});
        selected.add(id);
      });
      storePositions(pos);
    });
    daqDialog.close();fit();
  };
  daqDialog.showModal();
};
function daqPlot(data){
  const ctx=$("daqChart").getContext("2d");
  ctx.clearRect(0,0,1080,450);
  ctx.strokeStyle="#2c465c";ctx.lineWidth=2;
  for(let y=64;y<=384;y+=80){ctx.beginPath();ctx.moveTo(90,y);ctx.lineTo(1040,y);ctx.stroke();}
  if(!data?.rows.length)return;
  const values=data.rows.flat(),lo=Math.min(...values),hi=Math.max(...values);
  ctx.font="24px monospace";ctx.fillStyle="#c5dbea";
  ctx.fillText(hi.toFixed(1),6,73);ctx.fillText(lo.toFixed(1),6,390);
  ctx.fillText(t("標本番号","Sample index")+"  0",90,430);ctx.fillText(String(data.rows.length-1),950,430);
  data.channels.forEach((ch,c)=>{
    ctx.fillStyle=ctx.strokeStyle=["#50e5ca","#ffbe6e","#b8a6ff"][c];
    ctx.fillText(ch+" / "+data.unit,90+c*310,39);ctx.lineWidth=4;ctx.beginPath();
    let last;
    data.rows.forEach((row,i)=>{
      const x=90+950*i/Math.max(data.rows.length-1,1),y=hi===lo?224:384-320*(row[c]-lo)/(hi-lo);
      if(i&&data.unit!=="V")ctx.lineTo(x,last);
      ctx.lineTo(x,y);last=y;
      if(data.rows.length===1)ctx.fillRect(x-5,y-5,10,10);
    });ctx.stroke();
  });
}
