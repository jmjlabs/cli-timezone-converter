import init, { convert_time } from "./pkg/cli_timezone_converter.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const countBadge = document.getElementById("countBadge");
const dtEl = document.getElementById("dtInput");
const fromEl = document.getElementById("fromTz");
const targetsEl = document.getElementById("targetsInput");
let ready = false;

function run() {
  if (!ready) return;
  const res = JSON.parse(convert_time(dtEl.value, fromEl.value, targetsEl.value, Date.now()));
  if (!res.ok) {
    countBadge.textContent = "Error";
    terminalEl.textContent = `cli-timezone-converter: ${res.error}`;
    return;
  }
  countBadge.textContent = `${res.count} zone${res.count === 1 ? "" : "s"}`;
  terminalEl.textContent = res.output;
}

for (const btn of document.querySelectorAll("[data-dt]")) {
  btn.addEventListener("click", () => {
    dtEl.value = btn.dataset.dt;
    run();
  });
}
for (const el of [dtEl, fromEl, targetsEl]) el.addEventListener("input", run);
document.getElementById("runBtn").addEventListener("click", run);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  run();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
