runChecks("results page").then((r) => {
  const ok = r.helper?.service === "ok";
  document.title = ok ? "PASS" : "FAIL";
  document.getElementById("verdict").textContent = ok
    ? "PASS: the extension reached the app"
    : r.helper ? "PARTLY: the helper ran but could not reach the app" : "FAIL: the helper did not start";
  document.getElementById("more").textContent = ok ? "You can close this tab." : "Direct local connection: " + (r.direct ? "works" : "does not work");
  document.getElementById("raw").textContent = JSON.stringify(r, null, 2);
});
