if (typeof importScripts === "function") importScripts("test.js"); // Chrome; Firefox loads it from the manifest
const b = globalThis.browser ?? globalThis.chrome;
runChecks("background");
b.runtime.onInstalled.addListener(() => b.tabs.create({ url: b.runtime.getURL("results.html") }));
b.action.onClicked.addListener(() => b.tabs.create({ url: b.runtime.getURL("results.html") }));
