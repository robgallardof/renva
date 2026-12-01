(() => {
  let language = navigator.language.slice(0, 2).toLowerCase();
  let saved = null;
  try {
    saved = JSON.parse(localStorage.getItem("renva-preferences-v1") || "{}").state || null;
    if (saved?.language) language = saved.language;
  } catch {
    /* Use browser language. */
  }
  const text =
    {
      en: [
        "Starting your local workspace…",
        "Renva is taking longer than expected to start.",
        "Try again",
      ],
      es: [
        "Preparando tu espacio de trabajo local…",
        "Renva está tardando más de lo esperado en iniciar.",
        "Intentar de nuevo",
      ],
    }[language] || [
      "Starting your local workspace…",
      "Renva is taking longer than expected to start.",
      "Try again",
    ];

  const loader = document.getElementById("startup-loader");
  if (!loader) return;
  const colorMode = saved?.colorMode;
  const prefersLight =
    colorMode === "light" ||
    (!colorMode && window.matchMedia("(prefers-color-scheme: light)").matches);
  if (prefersLight) {
    loader.dataset.startupTheme = "light";
    document.documentElement.style.background = "#f4f7fb";
    document.body.style.background = "#f4f7fb";
  }

  const started = performance.now();
  const status = document.getElementById("startup-status");
  const retry = document.getElementById("startup-retry");
  if (status) status.textContent = text[0];
  if (retry) {
    retry.textContent = text[2];
    retry.addEventListener("click", () => location.reload());
  }

  const showRetry = () => {
    if (loader.isConnected && !loader.classList.contains("startup-done")) {
      if (status) status.textContent = text[1];
      if (retry) retry.hidden = false;
    }
  };
  const onError = (event) => {
    if (event.error || event.target instanceof HTMLScriptElement) showRetry();
  };
  const timer = setTimeout(showRetry, 15000);
  window.addEventListener("error", onError, true);
  window.addEventListener("unhandledrejection", showRetry);

  const cleanup = () => {
    if (!loader.isConnected) return;
    loader.hidden = true;
    loader.remove();
    document.documentElement.style.removeProperty("background");
    document.body.style.removeProperty("background");
    void document.documentElement.offsetHeight;
    requestAnimationFrame(() => window.dispatchEvent(new Event("resize")));
  };

  window.addEventListener(
    "renva-ready",
    () => {
      clearTimeout(timer);
      window.removeEventListener("error", onError, true);
      window.removeEventListener("unhandledrejection", showRetry);
      const delay = Math.max(0, 220 - (performance.now() - started));
      setTimeout(() => {
        if (!loader.isConnected) return;
        loader.removeAttribute("role");
        loader.setAttribute("aria-hidden", "true");
        loader.classList.add("startup-done");
        const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
        setTimeout(cleanup, reduced ? 0 : 160);
      }, delay);
    },
    { once: true },
  );
})();
