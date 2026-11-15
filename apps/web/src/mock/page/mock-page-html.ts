/* a self-contained page: button, slider, canvas loop */
export const MOCK_PAGE_HTML = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Orbit toy</title>
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>
  :root { color-scheme: light dark; --bg: #f6f5f1; --ink: #1d2523; --dim: #67716e; --line: #d9d7cf; --dot: #0f7f72; }
  @media (prefers-color-scheme: dark) { :root { --bg: #14181a; --ink: #e6ebe9; --dim: #8b9693; --line: #2c3436; --dot: #3dc2b0; } }
  * { box-sizing: border-box; }
  body { margin: 0; min-height: 100vh; display: flex; flex-direction: column; gap: 16px; padding: 28px; background: var(--bg); color: var(--ink); font: 15px/1.4 system-ui, sans-serif; }
  h1 { margin: 0; font-size: 26px; font-weight: 600; }
  p { margin: 0; color: var(--dim); }
  canvas { background: repeating-radial-gradient(circle at 50% 50%, transparent 0 38px, var(--line) 38px 39px); width: 100%; flex: 1; min-height: 220px; border: 1px solid var(--line); border-radius: 12px; }
  .row { display: flex; align-items: center; gap: 14px; flex-wrap: wrap; }
  button { padding: 9px 16px; border: 1px solid var(--line); border-radius: 999px; background: transparent; color: var(--ink); font: inherit; cursor: pointer; }
  button:hover { border-color: var(--dot); }
  input[type=range] { accent-color: var(--dot); width: 180px; }
  output { min-width: 3ch; font-variant-numeric: tabular-nums; color: var(--dim); }
</style>
</head>
<body>
  <h1>Orbit toy</h1>
  <p>Press the button to add a planet. Drag the slider to change the speed.</p>
  <canvas id="sky" width="640" height="360"></canvas>
  <div class="row">
    <button id="add" type="button">Add planet</button>
    <label for="speed">Speed</label>
    <input id="speed" type="range" min="0" max="10" value="4">
    <output id="speed-out">4</output>
    <span id="count" style="color: var(--dim)">3 planets</span>
  </div>
<script>
  var canvas = document.getElementById("sky");
  var ctx = canvas.getContext("2d");
  var speed = 4;
  var planets = [{ r: 50, a: 0 }, { r: 90, a: 2 }, { r: 130, a: 4 }];
  var style = getComputedStyle(document.documentElement);
  document.getElementById("add").addEventListener("click", function () {
    planets.push({ r: 40 + Math.random() * 120, a: Math.random() * 6.28 });
    document.getElementById("count").textContent = planets.length + " planets";
  });
  document.getElementById("speed").addEventListener("input", function (event) {
    speed = Number(event.target.value);
    document.getElementById("speed-out").textContent = String(speed);
  });
  function frame() {
    canvas.width = canvas.clientWidth;
    canvas.height = canvas.clientHeight;
    var w = canvas.width;
    var h = canvas.height;
    var dot = style.getPropertyValue("--dot").trim();
    var line = style.getPropertyValue("--line").trim();
    ctx.clearRect(0, 0, w, h);
    ctx.strokeStyle = line;
    ctx.fillStyle = dot;
    planets.forEach(function (planet) {
      planet.a += (speed / 400) * (160 / planet.r);
      ctx.beginPath();
      ctx.arc(w / 2, h / 2, planet.r, 0, 6.2832);
      ctx.stroke();
      ctx.beginPath();
      ctx.arc(w / 2 + Math.cos(planet.a) * planet.r, h / 2 + Math.sin(planet.a) * planet.r, 7, 0, 6.2832);
      ctx.fill();
    });
    ctx.beginPath();
    ctx.arc(w / 2, h / 2, 12, 0, 6.2832);
    ctx.fill();
    requestAnimationFrame(frame);
  }
  frame();
</script>
</body>
</html>
`;
