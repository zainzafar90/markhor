/* demo flag only; real pages use links */
enum PageDemoSample {
    static let html = #"""
    <!doctype html>
    <html lang="en">
    <head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>Pulse toy</title>
    <style>
      :root { color-scheme: light dark; font-family: -apple-system, system-ui, sans-serif; }
      * { box-sizing: border-box; }
      body { margin: 0; overflow-x: hidden; padding: 20px; background: #f6f5f2; color: #1b1b1a; }
      @media (prefers-color-scheme: dark) { body { background: #151716; color: #ecebe7; } }
      h1 { font-size: 22px; margin: 0 0 4px; }
      p { margin: 0 0 16px; opacity: .65; font-size: 14px; }
      canvas { width: 100%; max-width: 100%; height: 220px; border-radius: 16px; background: rgba(127,127,127,.12); display: block; }
      .row { display: flex; align-items: center; gap: 14px; margin-top: 18px; }
      button { font: 600 16px system-ui; padding: 12px 22px; border: 0; border-radius: 999px; background: #0f8f86; color: #fff; }
      button:active { opacity: .7; }
      input[type=range] { flex: 1; min-width: 0; accent-color: #0f8f86; }
      #count { font-variant-numeric: tabular-nums; min-width: 4ch; text-align: right; }
    </style>
    </head>
    <body>
    <h1>Pulse toy</h1>
    <p>A page the agent built. It runs right here. <a href="https://example.com/toys">About toys</a></p>
    <canvas id="c"></canvas>
    <div class="row">
      <button id="b">Pulse</button>
      <span id="count">0</span>
    </div>
    <div class="row">
      <label for="s">Speed</label>
      <input id="s" type="range" min="1" max="10" value="3">
      <span id="speed">3</span>
    </div>
    <script>
      const canvas = document.getElementById("c");
      const ctx = canvas.getContext("2d");
      let pulses = 0, speed = 3, t = 0, boost = 0;
      function fit() {
        const ratio = window.devicePixelRatio || 1;
        canvas.width = canvas.clientWidth * ratio;
        canvas.height = canvas.clientHeight * ratio;
        ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      }
      function draw() {
        const w = canvas.clientWidth, h = canvas.clientHeight;
        ctx.clearRect(0, 0, w, h);
        for (let i = 0; i < 9; i++) {
          const a = t * 0.02 * speed + i * 0.7;
          const r = 34 + boost * 22 + i * 8;
          ctx.beginPath();
          ctx.arc(w / 2 + Math.cos(a) * r * 2, h / 2 + Math.sin(a * 1.3) * r * 0.7, 9 + boost * 6, 0, 7);
          ctx.fillStyle = "hsl(" + (170 + i * 14) + ",65%,52%)";
          ctx.fill();
        }
        boost *= 0.94;
        t++;
        requestAnimationFrame(draw);
      }
      document.getElementById("b").onclick = () => {
        pulses++;
        boost = 1;
        document.getElementById("count").textContent = pulses;
      };
      document.getElementById("s").oninput = (e) => {
        speed = +e.target.value;
        document.getElementById("speed").textContent = speed;
      };
      addEventListener("resize", fit);
      fit();
      draw();
    </script>
    </body>
    </html>
    """#
}
