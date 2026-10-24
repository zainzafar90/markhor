import { createRoot } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { WorkspaceShell } from "./shell/workspace-shell";
import "./workspace.css";

const client = new QueryClient();
createRoot(document.getElementById("root")!).render(
  <QueryClientProvider client={client}>
    <WorkspaceShell />
  </QueryClientProvider>,
);
