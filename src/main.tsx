import ReactDOM from "react-dom/client";
import App from "./App";
import { DynamicIslandProvider } from "./features/dynamic-island/DynamicIslandContext";
import { MotionProvider } from "./motion/MotionProvider";
import { I18nProvider } from "./i18n/I18nContext";
import { RestoreStateProvider } from "./features/markdown-importer/RestoreContext";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <I18nProvider>
    <MotionProvider>
      <DynamicIslandProvider>
        <RestoreStateProvider>
          <App />
        </RestoreStateProvider>
      </DynamicIslandProvider>
    </MotionProvider>
  </I18nProvider>,
);
