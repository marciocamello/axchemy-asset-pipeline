import { NavLink, Outlet, useLocation } from "react-router";
import {
  CalendarClock,
  Cloud,
  Folder,
  House,
  Plug,
  Plus,
  Settings,
  Shield,
  type LucideIcon,
} from "lucide-react";
import { cn } from "@/lib/utils";
import { useMachine } from "@/data/queries";
import { Toaster } from "@/components/ui/sonner";
import { useIsFetching, useIsMutating, useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { ActivityDock } from "@/components/activity/ActivityDock";
import { DialogHost } from "@/components/common/dialogs";
import { startOpListener } from "@/data/ops";
import { inTauri, setAppLogDebug } from "@/data/api";
import { getTheme, setTheme, useResolvedTheme } from "@/data/theme";
import { setLang, t, useLang } from "@/i18n";
import { useSettings } from "@/data/queries";

type NavItem = { to: string; label: string; icon: LucideIcon; end?: boolean; match?: string };

// Rótulos em português; traduzidos ao desenhar (`t(item.label)`).

const mainNav: NavItem[] = [
  { to: "/", label: "Visão geral", icon: House, end: true },
  { to: "/projetos", label: "Projetos", icon: Folder, match: "/projetos" },
  { to: "/novo", label: "Novo projeto", icon: Plus },
  { to: "/remotes", label: "Remotes (rclone)", icon: Cloud },
  { to: "/backups", label: "Backups (Restic)", icon: Shield },
  { to: "/agendamentos", label: "Agendamentos", icon: CalendarClock },
  { to: "/backends", label: "Backends LFS", icon: Plug },
];

function SidebarLink({ item }: { item: NavItem }) {
  const Icon = item.icon;
  const { pathname } = useLocation();
  return (
    <NavLink
      to={item.to}
      end={item.end}
      className={({ isActive }) => {
        const active = isActive || (item.match !== undefined && pathname.startsWith(item.match));
        return cn(
          "flex min-h-10 items-center gap-2.5 rounded-lg px-3 text-sm font-medium no-underline",
          active
            ? "bg-ax-active text-ax-link hover:text-ax-link"
            : "text-ax-text-2 hover:bg-ax-hover hover:text-ax-text",
        );
      }}
    >
      <Icon className="size-[18px]" strokeWidth={1.8} aria-hidden="true" />
      {t(item.label)}
    </NavLink>
  );
}

function Sidebar() {
  const { data: machine } = useMachine();
  return (
    <nav
      aria-label={t("Principal")}
      className="sticky top-0 flex h-screen w-[232px] flex-none flex-col gap-1 overflow-y-auto border-r border-ax-sidebar-line bg-ax-sidebar px-3.5 py-5"
    >
      <div className="flex items-center gap-2.5 px-2 pt-1 pb-5">
        <div className="flex size-8 items-center justify-center rounded-lg bg-ax-accent text-[15px] font-bold text-ax-accent-ink">
          Ax
        </div>
        <div>
          <div className="text-[15px] font-bold">AxChemy</div>
          <div className="text-xs text-ax-faint">Asset Pipeline</div>
        </div>
      </div>
      {mainNav.map((item) => (
        <SidebarLink key={item.to} item={item} />
      ))}
      <div className="min-h-6 grow" />
      <SidebarLink item={{ to: "/configuracoes", label: "Configurações", icon: Settings }} />
      {machine ? (
        <div className="mt-2 flex flex-col gap-1.5 rounded-[10px] border border-ax-line bg-ax-card p-3 text-xs text-ax-text-2">
          <div className="flex items-center gap-2">
            <span
              className={cn(
                "size-2 rounded-full",
                machine.schedulerActive ? "bg-ax-accent" : "bg-ax-faint",
              )}
            />
            <span className="font-semibold text-ax-text">{machine.name}</span>
          </div>
          <div>
            {machine.schedulerText ??
              (machine.schedulerActive ? t("Agendador ativo") : t("Sem agendamentos"))}{" "}
            · CLI <span className="font-mono">{machine.cli}</span>
          </div>
          {machine.home ? (
            <div className="truncate font-mono text-[11px] text-ax-faint" title={machine.home}>
              {machine.home}
            </div>
          ) : null}
        </div>
      ) : null}
    </nav>
  );
}

/** Linha fina no topo enquanto o app conversa com o núcleo (consultas e ações). */
function BusyBar() {
  const busy = useIsFetching() + useIsMutating() > 0;
  return (
    <div
      aria-hidden
      className={cn(
        "pointer-events-none fixed inset-x-0 top-0 z-50 h-0.5 overflow-hidden transition-opacity duration-300",
        busy ? "opacity-100" : "opacity-0",
      )}
    >
      <div className="ax-indeterminate absolute inset-y-0 w-1/4 bg-ax-accent" />
    </div>
  );
}

/** Último idioma visto: ao trocar, as consultas refazem os textos montados no núcleo. */
let lastLang: string | null = null;

export function AppShell() {
  useEffect(startOpListener, []);
  const lang = useLang();
  const qc = useQueryClient();
  useEffect(() => {
    if (lastLang !== null && lastLang !== lang) void qc.invalidateQueries();
    lastLang = lang;
  }, [lang, qc]);
  const { data: settings } = useSettings();
  useEffect(() => setAppLogDebug(!!settings?.debug), [settings?.debug]);
  // O que está gravado em Configurações manda; a cópia local só serve à primeira pintura.
  useEffect(() => {
    if (!inTauri || !settings) return;
    if (settings.theme !== getTheme()) setTheme(settings.theme);
    setLang(settings.language);
  }, [settings]);
  const theme = useResolvedTheme();
  return (
    <div className="flex min-h-screen bg-ax-bg text-ax-text">
      <BusyBar />
      <Sidebar />
      <main className="flex min-w-0 flex-1 flex-col gap-6 px-10 pt-8 pb-24">
        <Outlet />
      </main>
      <ActivityDock />
      <DialogHost />
      <Toaster position="top-right" richColors closeButton theme={theme} />
    </div>
  );
}
