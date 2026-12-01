const strings = {
  en: {
    language: "Language",
    workspace: "YOUR LOCAL FILE TOOLKIT",
    statement: "Convert everything locally.",
    intro: "40+ formats, lossless HD images, visual PDFs, and codecs — zero uploads.",
    badge: "WINDOWS DESKTOP",
    title: "Your studio is ready.",
    description:
      "Install Renva to convert files, optimize images losslessly, edit PDFs, and decode formats completely offline.",
    destination: "Installed for this Windows user",
    destinationDetail: "Renva will appear in your Start menu and installed apps.",
    installing: "Installing Renva. This may take a moment…",
    install: "Install Renva",
    local: "Your files never leave your device.",
    success: "Renva is ready.",
    successDetail: "Open Renva from your Start menu or launch it right now.",
    failure: "We couldn't complete the installation. Please try again.",
    retry: "Try again",
    launch: "Open Renva",
    close: "Close",
    launchFailure:
      "Renva could not be opened. You can try again or open it from the Start menu.",
  },
  es: {
    language: "Idioma",
    workspace: "TU ESTUDIO LOCAL DE ARCHIVOS",
    statement: "Convierte todo localmente.",
    intro: "+40 formatos, imágenes HD sin pérdida, PDF visual y codificadores — sin subidas.",
    badge: "APLICACIÓN PARA WINDOWS",
    title: "Tu estudio está listo.",
    description:
      "Instala Renva para convertir archivos, optimizar imágenes sin pérdida, editar PDFs y decodificar formatos 100% sin conexión.",
    destination: "Instalación para este usuario de Windows",
    destinationDetail: "Renva aparecerá en el menú Inicio y en las aplicaciones instaladas.",
    installing: "Instalando Renva. Esto puede tardar un momento…",
    install: "Instalar Renva",
    local: "Tus archivos nunca salen de tu dispositivo.",
    success: "Renva está listo.",
    successDetail: "Abre Renva desde el menú Inicio o inícialo ahora mismo.",
    failure: "No se pudo completar la instalación. Inténtalo de nuevo.",
    retry: "Intentar de nuevo",
    launch: "Abrir Renva",
    close: "Cerrar",
    launchFailure:
      "No se pudo abrir Renva. Inténtalo de nuevo o ábrelo desde el menú Inicio.",
  },
};

const select = document.querySelector("#language");
const button = document.querySelector("#install");
const message = document.querySelector("#message");
let state = "ready";
let failureDetail = "";

function translate() {
  const text = strings[select.value];
  document.documentElement.lang = select.value;
  for (const element of document.querySelectorAll("[data-i18n]")) {
    element.textContent = text[element.dataset.i18n];
  }
  if (state === "success") {
    document.querySelector("#heading").textContent = text.success;
    document.querySelector("#description").textContent = text.successDetail;
  }
  if (state === "error") {
    message.textContent = `${text.failure} ${failureDetail}`;
    button.querySelector("span").textContent = text.retry;
  }
}

select.value = navigator.language.toLowerCase().startsWith("es") ? "es" : "en";
document.querySelector("#year").textContent = String(new Date().getFullYear());
if (window.__TAURI__?.core) {
  window.__TAURI__.core
    .invoke("version")
    .then((version) => {
      document.querySelector("#version").textContent = `v${version}`;
    })
    .catch(() => {});
}
select.addEventListener("change", translate);

button.addEventListener("click", async () => {
  state = "installing";
  message.textContent = "";
  button.disabled = true;
  document.querySelector("#progress").hidden = false;
  try {
    await window.__TAURI__.core.invoke("install");
    state = "success";
    document.querySelector("#details").hidden = true;
    button.hidden = true;
    document.querySelector("#finish-actions").hidden = false;
    translate();
  } catch (error) {
    state = "error";
    failureDetail = String(error);
    button.disabled = false;
    translate();
  } finally {
    document.querySelector("#progress").hidden = true;
  }
});

translate();

document.querySelector("#launch").addEventListener("click", async (event) => {
  event.currentTarget.disabled = true;
  message.textContent = "";
  try {
    await window.__TAURI__.core.invoke("launch");
  } catch (error) {
    message.textContent = `${strings[select.value].launchFailure} ${String(error)}`;
    event.currentTarget.disabled = false;
  }
});

document
  .querySelector("#close")
  .addEventListener("click", () => window.__TAURI__.core.invoke("close_installer"));
