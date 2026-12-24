// UI-016. Straight-alpha row-major RGBA8 to opaque canvas bytes.
function rgbaPixels(value, width, height, background) {
  if (![width, height].every(n => Number.isInteger(n) && n > 0 && n <= 4294967295))
    throw Error(t("幅と高さは1～4294967295の整数で指定してください。",
      "Use integer dimensions from 1 to 4294967295."));
  const raw = Array.isArray(value?.bytes);
  if (!raw && !isByteVector(value))
    throw Error(t("画素には u8 配列を指定してください。", "Use a u8 vector for the pixel data."));
  if (typeof background !== "string" || !/^#[0-9a-f]{6}$/i.test(background))
    throw Error(t("背景色は #RRGGBB で指定してください。", "Use #RRGGBB for the background."));

  // Check the full product before converting a length to Number or allocating.
  const bytes = 4n * BigInt(width) * BigInt(height);
  if (bytes > 1000000n)
    throw Error(t("画素データは最大100万バイトです。", "Pixel data is limited to 1,000,000 bytes."));
  const source = raw ? value.bytes : value.values;
  if (source.length !== Number(bytes))
    throw Error(t("必要なバイト数 ", "Expected bytes ") + bytes +
      t("、入力 ", " · Received ") + source.length);

  const rgb = [1, 3, 5].map(i => parseInt(background.slice(i, i + 2), 16));
  const pixels = new Uint8ClampedArray(source.length);
  for (let i = 0; i < source.length; i++) {
    const text = source[i];
    const n = raw ? text : typeof text === "string" ? Number(text) : NaN;
    if (!Number.isInteger(n) || !(n >= 0 && n <= 255) || !/^[+-]?\d+$/.test(text))
      throw Error(t("0～255の整数が必要です。バイト位置 ", "Expected an integer from 0 to 255 at byte ") + i);
    pixels[i] = n;
  }
  for (let i = 0; i < pixels.length; i += 4) {
    const alpha = pixels[i + 3];
    for (let c = 0; c < 3; c++) {
      // Numerator <= 65025, exactly representable before the single rounding.
      const sum = pixels[i + c] * alpha + rgb[c] * (255 - alpha);
      pixels[i + c] = Math.floor((sum + 127) / 255);
    }
    pixels[i + 3] = 255;
  }
  return pixels;
}

const imagePreferences = new WeakMap();
function addImageButton(card, node, value, caption) {
  const open = button(card.querySelector(".dash-name"), t("画像を表示", "Image"), () => {
    if (composing || !open.isConnected || $("imageDialog")) return;
    const dialog = el(document.body, "dialog");
    dialog.id = "imageDialog";
    dialog.setAttribute("aria-labelledby", "imageTitle");
    dialog.onclose = () => dialog.remove();
    dialog.oncancel = e => { if (composing) e.preventDefault(); };
    const header = el(dialog, "header");
    el(header, "h2", caption).id = "imageTitle";
    button(header, t("閉じる", "Close"), () => { if (!composing) dialog.close(); });
    const length = (value.bytes ?? value.values).length;
    const saved = imagePreferences.get(node);
    const prefs = saved?.length === length ? saved : null;
    const side = Math.sqrt(length / 4);
    const square = Number.isInteger(side) && side > 0;
    el(dialog, "p", length + t(" バイト · 左上から行順の RGBA8", " bytes · RGBA8, row by row from top left"));
    const controls = el(dialog, "div", undefined, "imageControls");
    function field(id, name, initial, type = "text") {
      const input = el(el(controls, "label", name), "input");
      input.id = id;
      input.type = type;
      if (type === "text") input.inputMode = "numeric";
      input.value = initial;
      return input;
    }
    const width = field("imageWidth", t("幅", "Width"), prefs?.w ?? (square ? side : ""));
    const height = field("imageHeight", t("高さ", "Height"), prefs?.h ?? (square ? side : ""));
    const color = field("imageBackground", t("背景色", "Background"), prefs?.bg ?? "#ffffff", "color");
    button(controls, t("表示に適用", "Apply view"), update, "primary").id = "imageApply";
    const error = el(dialog, "div");
    error.id = "imageError";
    error.setAttribute("role", "alert");
    const view = el(dialog, "figure");
    function update() {
      if (composing || !dialog.open) return;
      try {
        const [w,h] = [width,height].map(input => /^\d+$/.test(input.value) ? Number(input.value) : NaN);
        const bg = color.value;
        const pixels = rgbaPixels(value,w,h,bg);
        // Tile thin strips beyond browser canvas limits. Build off screen so
        // a failed allocation never replaces the last successful preview.
        const tiles = document.createElement("div");
        tiles.className = "imageTiles";
        tiles.style.flexDirection = w > h ? "row" : "column";
        const limit = 8192;
        tiles.style.width = Math.max(w,h) > limit ? w + "px" : "max(" + Math.max(1,w/h) + "px, min(100%, " + (48*w/h) + "vh))";
        tiles.style.aspectRatio = w + " / " + h;
        tiles.setAttribute("role", "img");
        tiles.setAttribute("aria-label", caption);

        for (let y = 0; y < h; y += limit) {
          for (let x = 0; x < w; x += limit) {
            const canvas = el(tiles, "canvas");
            if (!x && !y) canvas.id = "imageCanvas";
            const tw = canvas.width = Math.min(w-x,limit);
            const th = canvas.height = Math.min(h-y,limit);
            canvas.style.width = Math.max(w,h) > limit ? tw + "px" : 100*tw/w + "%";
            canvas.style.height = Math.max(w,h) > limit ? th + "px" : 100*th/h + "%";
            const ctx = canvas.getContext("2d");
            const failure = t("この寸法では描画できません。", "Canvas dimensions unsupported.");
            if (!ctx) throw Error(failure);
            const tile = ctx.createImageData(tw,th);
            for (let row = 0; row < th; row++) {
              const offset = ((y+row)*w + x)*4;
              tile.data.set(pixels.subarray(offset,offset+4*tw),row*4*tw);
            }
            ctx.putImageData(tile,0,0);
            if (ctx.isContextLost?.()) throw Error(failure);
          }
        }
        view.replaceChildren(tiles);
        el(view, "figcaption", w + " × " + h + " · " + bg);
        imagePreferences.set(node, {w,h,bg,length});
        error.textContent = "";
      } catch (e) {
        error.textContent = e.message;
      }
    }
    dialog.showModal();
    if (prefs || square) update();
  }, "imageOpen");
}
