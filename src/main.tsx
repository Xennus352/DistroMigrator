import ReactDOM from "react-dom/client";
import App from "./App";
import { DynamicIslandProvider } from "./features/dynamic-island/DynamicIslandContext";
import { MotionProvider } from "./motion/MotionProvider";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <MotionProvider>
    <DynamicIslandProvider>
      <App />
    </DynamicIslandProvider>
  </MotionProvider>,
);
