(() => {
  let saved;
  try { saved = localStorage.getItem("distromigrator-theme"); } catch (_) { /* Storage can be unavailable. */ }
  const theme = saved === "light" || saved === "dark"
    ? saved
    : matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.colorScheme = theme;
})();
