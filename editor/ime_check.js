// Entry point only for the standalone check. No projects are opened or saved.
(() => {
  refreshRecovery = scheduleRecovery = flushRecovery = recoveryLoaded = () => {};
  const main = document.querySelector("main");
  for (const region of document.querySelectorAll("body > header, main > section, main > aside:first-of-type"))
    region.inert = true;
  const guide = el(main, "div");
  guide.id = "imeGuide";
  main.prepend(guide);
  el(guide, "small", document.title.split(" · ")[0] + "   /   IME");
  const heading = el(guide, "h1");
  const options = el(guide, "div");
  options.id = "imeOptions";
  function choose(id, values) {
    const label = el(options, "label");
    const caption = el(label, "span");
    const select = el(label, "select");
    select.id = id;
    for (const v of values) select.add(new Option(v, v));
    select.onchange = () => reset(false);
    return (title, names) => {
      caption.textContent = title;
      names.forEach((text, i) => select.options[i].textContent = text);
      return select.value;
    };
  }
  const language = choose("imeLanguage", ["ja", "en"]);
  const subject = choose("imeKind", ["text", "enum"]);
  const operation = choose("imeAction", ["mouse", "enter", "cancel", "blur"]);
  const step = el(guide, "p");
  step.id = "imeStep";
  const start = button(guide, "", () => reset(true), "primary");
  start.id = "imeStart";
  const count = el(guide, "b");
  count.id = "imeCount";
  const outcome = el(guide, "p");
  outcome.id = "imeOutcome";
  outcome.setAttribute("role", "status");
  const events = el(guide, "p", "", "imeNote");
  events.id = "imeEvents";
  const results = el(guide, "p", "", "imeNote");
  const note = el(guide, "p", "", "imeNote");
  const scores = new Map();
  let round = 0;
  // Disable whole-editor shortcuts in the separate exercise. Leave native
  // input, navigation and composition events to the original controls.
  window.addEventListener("keydown", e => {
    if (!e.target.closest("input,textarea,select")) {
      e.stopImmediatePropagation();
      if (e.key === "F5" && !composing && !e.isComposing) e.preventDefault();
    }
  }, true);

  function reset(active) {
    const ticket = ++round;
    events.textContent = "";
    en = $("imeLanguage").value === "en";
    const lang = language(t("表示", "Language"), ["日本語", "English"]);
    const kind = subject(t("入力欄", "Field"), t(["文字列ケース", "列挙項目"], ["Text case", "Enum item"]));
    const names = t(["候補をクリック", "Enter 確定", "Esc 取消", "変換中に移動"],
      ["Click candidate", "Enter", "Esc", "Move during conversion"]);
    const action = operation(t("操作", "Action"), names);
    const group = lang + kind;
    if (!scores.has(group)) scores.set(group, {mouse:0, enter:0, cancel:0, blur:0, failed:0});
    const score = scores.get(group);
    function update() {
      count.textContent = (score.mouse + score.enter + score.cancel + score.blur) + " / 100";
      results.textContent = Object.keys(score).map((k,i) =>
        (names[i] || t("失敗", "Failed")) + " " + score[k]).join("   ·   ");
    }
    update();
    heading.textContent = t("日本語入力の手動確認", "Japanese IME check");
    start.textContent = t("1回試す", "Start one trial");
    const direction = {
      mouse:t("候補「測定開始」をマウスで確定してから、Bをクリックします。", "Click the candidate 測定開始, then click B."),
      enter:t("「測定開始」を Enter で確定してから、Bをクリックします。", "Commit 測定開始 with Enter, then click B."),
      cancel:t("Esc で変換を取り消し、Bをクリックします。", "Cancel composition with Esc, then click B."),
      blur:t("候補「測定開始」を確定する前に、Bをクリックします。", "Click B while 測定開始 is still being composed."),
    };
    step.textContent = t("開始後、青い A 欄で「そくていかいし」を変換。", "In blue field A, compose そくていかいし. ") + direction[action];
    note.textContent = t("B は緑色の「停止」です。指定の語だけでお試しください。回数は表示言語と入力欄ごとに集計し、再読込で消えます。操作方法は自己申告です。",
      "B is the green 停止 field. Use the sample words only. Counts are per language and field and reset on reload. You confirm which method you used.");
    const text = kind === "text";
    const doc = clone(text ? examples.bilingual : examples.enumeration);
    const id = text ? "sample" : "mode";
    const op = doc.graph.nodes.find(n => n.id === id).op;
    if (text) op.case.arms = {"準備":20, "停止":0};
    else {
      const items = op.enum_select.definition.items;
      items.find(i => i.id === 2).ja = "準備";
      items.reverse(); // Match field A, then B without changing the stable IDs.
    }
    load(doc, "IME");
    selected = new Set([id]);
    inspect();
    const [a,b] = text ? panel.querySelectorAll("textarea.key") :
      [2,0].map(i => panel.querySelector('#enumItems [data-item-id="' + i + '"] [data-field="ja"]'));
    for (const control of panel.querySelectorAll("input,textarea,button,select"))
      control.disabled = !active || (control !== a && control !== b);
    for (const [field, label] of [[a,"A"],[b,"B"]]) {
      field.dataset.imeField = label;
      field.parentElement.dataset.imeRow = label;
      field.setAttribute("aria-label", label + " · " + field.value);
      field.autocomplete = "off";
    }
    $("properties").textContent = t("A 準備　／　B 停止", "A 準備   /   B 停止");
    function status(state, message) {
      outcome.dataset.state = state;
      outcome.textContent = message;
    }
    if (!active) return status("ready", t("「1回試す」を押すと、A 欄の「準備」が選択されます。", "Start a trial to select 準備 in field A."));
    status("waiting", t("入力待ち · 変換後に B をクリックしてください。", "Waiting for composition and a click on B."));
    const before = str(project);
    // Display only the order of these fixed event categories, never their data.
    const trace = [];
    let starts = 0, ends = 0, moving = false, pressed = false, clicked = false;
    let endedAsExpected = false, passed = false;
    function record(kind) {
      if (ticket === round && trace.length < 12) trace.push(kind);
    }
    a.addEventListener("compositionstart", () => {
      starts++;
      record(t("A 変換開始", "A start"));
    });
    a.addEventListener("compositionend", event => {
      ends++;
      endedAsExpected = event.data === (action === "cancel" ? "" : "測定開始");
      record(t("A 変換終了", "A end"));
      if (ticket === round && passed) {
        passed = false;
        score[action]--;
        score.failed++;
        update();
        events.textContent = trace.join(" → ");
        status("fail", t("判定後に A の変換終了が再度届きました。", "A received another composition end after the check."));
      }
    });
    b.addEventListener("pointerdown", () => {
      pressed = true;
      moving = activeCompositions.has(a);
      record(t("B 押下", "B press"));
    });
    b.addEventListener("focus", () => record(t("B フォーカス", "B focus")));
    b.addEventListener("click", () => {
      if (clicked || ticket !== round) return;
      clicked = true;
      record(t("B クリック", "B click"));
      const startTime = performance.now();
      function check() {
        if (ticket !== round) return;
        const elapsed = performance.now() - startTime;
        // Some IMEs finish after focus moved to B. Give that same A field
        // time to settle without accepting input from a later trial.
        if (activeCompositions.has(a) && elapsed < 2000) return requestAnimationFrame(check);
        const issues = [];
        if (job || result || dirty || undo.length || redo.length || str(project) !== before)
          issues.push(t("実行状態か文書が変わりました。", "Run or document state changed."));
        if (!a.isConnected || !b.isConnected || document.activeElement !== b)
          issues.push(t("B にフォーカスが残っていません。", "B did not retain focus."));
        if (elapsed > 2000)
          issues.push(t("B のクリック後に2秒を超えました。", "More than two seconds elapsed after clicking B."));
        if (starts !== 1 || ends !== 1 || composing)
          issues.push(t("A の変換開始・終了を各1回確認できませんでした。", "Expected one start and one end in A."));
        if (ends === 1 && !endedAsExpected)
          issues.push(t("確定または取消の通知が期待と異なります。", "Commit or cancellation did not match the expected action."));
        if (!pressed || moving !== (action === "blur"))
          issues.push(t("B を押した時点の変換状態が選んだ操作と異なります。", "Composition state on pressing B did not match the chosen action."));
        if (b.value !== "停止") issues.push(t("B の値が変わりました。", "B changed."));
        if (a.value !== (action === "cancel" ? "準備" : "測定開始"))
          issues.push(t("A の値が期待と異なります。", "A did not match the expected value."));
        a.readOnly = b.readOnly = true;
        passed = !issues.length;
        if (passed) score[action]++;
        else score.failed++;
        update();
        events.textContent = trace.join(" → ");
        if (issues.length) status("fail", issues.join(" "));
        else status("pass", t("一致しました。次の確認も「1回試す」から始めます。", "Matched. Start another trial to continue."));
      }
      requestAnimationFrame(check);
    });
    a.focus();
    a.select();
  }
  reset(false);
})();
