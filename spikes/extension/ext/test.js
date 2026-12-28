// Runs every check and returns one plain object. Used by background.js and results.html.
const api = globalThis.browser ?? globalThis.chrome;
const HOST = "local.antigaming.spike";
const SERVICE = "http://127.0.0.1:47613";

async function runChecks(from) {
  const out = { from, agent: navigator.userAgent, id: api.runtime.id };
  try {
    // Same call the real extension will use: start the helper, send one message, read one reply.
    out.helper = await api.runtime.sendNativeMessage(HOST, { ask: "status" });
  } catch (e) {
    out.helperError = String(e?.message ?? e);
  }
  try {
    out.direct = await (await fetch(SERVICE + "/status")).json();
  } catch (e) {
    out.directError = String(e?.message ?? e);
  }
  try {
    await fetch(SERVICE + "/report", { method: "POST", body: JSON.stringify(out) });
  } catch {}
  return out;
}
globalThis.runChecks = runChecks;
