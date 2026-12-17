import { createHashRouter } from "react-router";
import { AppShell } from "@/components/layout/AppShell";
import { RouteError } from "@/components/layout/RouteError";
import { OverviewPage } from "@/pages/Overview";
import { ProjectPage } from "@/pages/Project";
import { ProjectsIndexPage } from "@/pages/Projects";
import { NewProjectPage } from "@/pages/NewProject";
import { RemotesPage } from "@/pages/Remotes";
import { BackupsPage } from "@/pages/Backups";
import { SchedulesPage } from "@/pages/Schedules";
import { BackendsPage } from "@/pages/Backends";
import { SettingsPage } from "@/pages/Settings";

/**
 * Hash router: funciona igual no `tauri dev` (Vite) e no app empacotado, onde não há
 * servidor para devolver o index.html em rotas profundas.
 */
export const router = createHashRouter([
  {
    path: "/",
    element: <AppShell />,
    errorElement: <RouteError />,
    children: [
      { index: true, element: <OverviewPage /> },
      { path: "projetos", element: <ProjectsIndexPage /> },
      { path: "projetos/:id", element: <ProjectPage /> },
      { path: "novo", element: <NewProjectPage /> },
      { path: "remotes", element: <RemotesPage /> },
      { path: "backups", element: <BackupsPage /> },
      { path: "agendamentos", element: <SchedulesPage /> },
      { path: "backends", element: <BackendsPage /> },
      { path: "configuracoes", element: <SettingsPage /> },
    ],
  },
]);
