import { Head, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import AppLayout from '../layouts/AppLayout';

interface SyslogEvent {
    id: number;
    router_ip: string;
    router_name: string;
    kind: string;
    severity: string;
    topic: string;
    actor: string | null;
    actor_ip: string | null;
    actor_proto: string | null;
    title: string;
    command_head: string | null;
    menu: string | null;
    action: string | null;
    impact: string | null;
    affects: string | null;
    raw_body: string;
    whatsapp_message: string | null;
    occurred_at: string;
}

interface RouterItem {
    id: number;
    ip_address: string;
    name: string;
    zabbix_host: string | null;
    is_active: boolean;
}

interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface PaginatedEvents {
    data: SyslogEvent[];
    links: PaginationLink[];
}

interface DashboardProps {
    events: PaginatedEvents;
    stats: {
        total_24h: number;
        changes_24h: number;
        critical_24h: number;
        login_fail_24h: number;
        routers_count: number;
    };
    routers: RouterItem[];
    filters: {
        q?: string | null;
        router_ip?: string | null;
        kind?: string | null;
    };
}

function kindBadgeClass(kind: string): string {
    switch (kind) {
        case 'critical':
            return 'bg-rose-950 text-rose-300 border-rose-800';
        case 'change':
            return 'bg-sky-950 text-sky-300 border-sky-800';
        case 'login_fail':
            return 'bg-amber-950 text-amber-300 border-amber-800';
        default:
            return 'bg-slate-800 text-slate-300 border-slate-700';
    }
}

export default function Dashboard({ events, stats, routers, filters }: DashboardProps) {
    const [selected, setSelected] = useState<SyslogEvent | null>(null);
    const [autoRefresh, setAutoRefresh] = useState(false);
    const [q, setQ] = useState(filters.q ?? '');
    const [routerIp, setRouterIp] = useState(filters.router_ip ?? '');
    const [kind, setKind] = useState(filters.kind ?? '');

    useEffect(() => {
        if (!autoRefresh) return;
        const timer = setInterval(() => {
            router.reload({ only: ['events', 'stats', 'routers'] });
        }, 10000);
        return () => clearInterval(timer);
    }, [autoRefresh]);

    const applyFilters = (e: React.FormEvent) => {
        e.preventDefault();
        router.get(
            '/',
            {
                q: q || undefined,
                router_ip: routerIp || undefined,
                kind: kind || undefined,
            },
            { preserveState: true },
        );
    };

    return (
        <AppLayout>
            <Head title="Dashboard · MikroTik Syslog Hub" />

            <div className="grid grid-cols-2 md:grid-cols-5 gap-3 mb-6">
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                    <div className="text-xs text-slate-400">Events (24h)</div>
                    <div className="text-2xl font-bold mt-1">{stats.total_24h}</div>
                </div>
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                    <div className="text-xs text-slate-400">Config Changes (24h)</div>
                    <div className="text-2xl font-bold text-sky-400 mt-1">{stats.changes_24h}</div>
                </div>
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                    <div className="text-xs text-slate-400">Critical / Reboot (24h)</div>
                    <div className="text-2xl font-bold text-rose-400 mt-1">{stats.critical_24h}</div>
                </div>
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                    <div className="text-xs text-slate-400">Login Failures (24h)</div>
                    <div className="text-2xl font-bold text-amber-400 mt-1">{stats.login_fail_24h}</div>
                </div>
                <div className="rounded-xl border border-slate-800 bg-slate-900 p-4">
                    <div className="text-xs text-slate-400">Active Routers</div>
                    <div className="text-2xl font-bold text-emerald-400 mt-1">{stats.routers_count}</div>
                </div>
            </div>

            <form onSubmit={applyFilters} className="flex flex-wrap items-center gap-2 mb-4">
                <input
                    type="text"
                    value={q}
                    onChange={(e) => setQ(e.target.value)}
                    placeholder="Search title, affects, actor, command..."
                    className="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm w-64 focus:outline-none focus:border-sky-500"
                />
                <select
                    value={routerIp}
                    onChange={(e) => setRouterIp(e.target.value)}
                    className="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm"
                >
                    <option value="">All Routers</option>
                    {routers.map((r) => (
                        <option key={r.id} value={r.ip_address}>
                            {r.name} ({r.ip_address})
                        </option>
                    ))}
                </select>
                <select
                    value={kind}
                    onChange={(e) => setKind(e.target.value)}
                    className="bg-slate-900 border border-slate-700 rounded-lg px-3 py-1.5 text-sm"
                >
                    <option value="">All Types</option>
                    <option value="change">Config Change</option>
                    <option value="critical">Critical / Reboot</option>
                    <option value="login_fail">Login Fail</option>
                    <option value="login_ok">Login OK</option>
                    <option value="syslog">Syslog</option>
                </select>
                <button
                    type="submit"
                    className="bg-sky-600 hover:bg-sky-500 text-white text-sm px-4 py-1.5 rounded-lg cursor-pointer"
                >
                    Filter
                </button>
                <label className="ml-auto flex items-center gap-2 text-xs text-slate-400 cursor-pointer">
                    <input
                        type="checkbox"
                        checked={autoRefresh}
                        onChange={(e) => setAutoRefresh(e.target.checked)}
                        className="rounded bg-slate-800 border-slate-600"
                    />
                    Auto-refresh (10s)
                </label>
            </form>

            <div className="rounded-xl border border-slate-800 bg-slate-900 overflow-hidden">
                <div className="overflow-x-auto">
                    <table className="w-full text-sm text-left">
                        <thead className="bg-slate-800/70 text-xs uppercase text-slate-400">
                            <tr>
                                <th className="px-4 py-3">Time</th>
                                <th className="px-4 py-3">Router</th>
                                <th className="px-4 py-3">Type</th>
                                <th className="px-4 py-3">Summary &amp; Affects</th>
                                <th className="px-4 py-3">Actor</th>
                                <th className="px-4 py-3 text-right">Details</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-slate-800">
                            {events.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-4 py-10 text-center text-slate-500">
                                        No syslog events yet. Point MikroTik remote logging to UDP/TCP port 5514.
                                    </td>
                                </tr>
                            ) : (
                                events.data.map((ev) => (
                                    <tr key={ev.id} className="hover:bg-slate-800/40">
                                        <td className="px-4 py-3 whitespace-nowrap text-xs text-slate-400">
                                            {ev.occurred_at.replace('T', ' ').slice(0, 19)}
                                        </td>
                                        <td className="px-4 py-3 whitespace-nowrap">
                                            <div className="font-medium text-slate-200">{ev.router_name}</div>
                                            <div className="text-xs text-slate-500">{ev.router_ip}</div>
                                        </td>
                                        <td className="px-4 py-3 whitespace-nowrap">
                                            <span
                                                className={`px-2 py-0.5 text-xs rounded-full border ${kindBadgeClass(ev.kind)}`}
                                            >
                                                {ev.kind}
                                            </span>
                                        </td>
                                        <td className="px-4 py-3">
                                            <div className="font-medium text-slate-100">{ev.title}</div>
                                            {ev.impact && (
                                                <div className="text-xs text-amber-300/90 mt-0.5">
                                                    Impact: {ev.impact}
                                                </div>
                                            )}
                                            {ev.affects && (
                                                <div className="text-xs text-emerald-300/90 mt-0.5">
                                                    Affects: {ev.affects}
                                                </div>
                                            )}
                                            {ev.command_head && (
                                                <code className="inline-block mt-1 text-xs bg-slate-950 border border-slate-800 px-2 py-0.5 rounded text-slate-300">
                                                    {ev.command_head}
                                                </code>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 whitespace-nowrap text-xs text-slate-300">
                                            {ev.actor ? (
                                                <>
                                                    <div>{ev.actor}</div>
                                                    <div className="text-slate-500">
                                                        {ev.actor_proto} {ev.actor_ip}
                                                    </div>
                                                </>
                                            ) : (
                                                <span className="text-slate-600">—</span>
                                            )}
                                        </td>
                                        <td className="px-4 py-3 text-right">
                                            <button
                                                type="button"
                                                onClick={() => setSelected(ev)}
                                                className="text-xs text-sky-400 hover:text-sky-300 font-medium cursor-pointer"
                                            >
                                                Inspect
                                            </button>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>
            </div>

            {events.links.length > 3 && (
                <div className="mt-4 flex flex-wrap gap-1">
                    {events.links.map((link, idx) =>
                        link.url ? (
                            <Link
                                key={idx}
                                href={link.url}
                                className={`px-3 py-1.5 text-xs rounded-md border ${
                                    link.active
                                        ? 'bg-sky-600 border-sky-500 text-white'
                                        : 'bg-slate-900 border-slate-800 text-slate-300 hover:bg-slate-800'
                                }`}
                            >
                                {link.label.replace(/&laquo;/g, '«').replace(/&raquo;/g, '»')}
                            </Link>
                        ) : (
                            <span
                                key={idx}
                                className="px-3 py-1.5 text-xs rounded-md border border-slate-800/60 text-slate-600"
                            >
                                {link.label.replace(/&laquo;/g, '«').replace(/&raquo;/g, '»')}
                            </span>
                        ),
                    )}
                </div>
            )}

            {selected && (
                <div
                    className="fixed inset-0 z-50 bg-black/70 flex items-center justify-center p-4"
                    onClick={(e) => {
                        if (e.target === e.currentTarget) setSelected(null);
                    }}
                >
                    <div className="bg-slate-900 border border-slate-700 rounded-xl max-w-2xl w-full max-h-[85vh] overflow-y-auto p-6 space-y-4">
                        <div className="flex items-start justify-between gap-4">
                            <div>
                                <h3 className="text-lg font-semibold text-white">{selected.title}</h3>
                                <p className="text-xs text-slate-400">
                                    {selected.router_name} · {selected.router_ip}
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={() => setSelected(null)}
                                className="text-slate-400 hover:text-white text-sm cursor-pointer"
                            >
                                Close
                            </button>
                        </div>

                        {selected.impact && (
                            <div className="text-xs bg-slate-950 border border-slate-800 rounded-lg p-3">
                                <div className="text-amber-300 font-semibold">
                                    Impact: <span className="font-normal text-slate-200">{selected.impact}</span>
                                </div>
                                {selected.affects && (
                                    <div className="text-emerald-300 font-semibold mt-1">
                                        Affects: <span className="font-normal text-slate-200">{selected.affects}</span>
                                    </div>
                                )}
                            </div>
                        )}

                        {selected.whatsapp_message && (
                            <div>
                                <div className="text-xs uppercase text-slate-400 mb-1">WhatsApp Message Preview</div>
                                <pre className="bg-slate-950 border border-slate-800 rounded-lg p-3 text-xs text-slate-200 whitespace-pre-wrap font-mono">
                                    {selected.whatsapp_message}
                                </pre>
                            </div>
                        )}

                        <div>
                            <div className="text-xs uppercase text-slate-400 mb-1">Raw Syslog Body</div>
                            <pre className="bg-slate-950 border border-slate-800 rounded-lg p-3 text-xs text-slate-400 whitespace-pre-wrap font-mono">
                                {selected.raw_body}
                            </pre>
                        </div>
                    </div>
                </div>
            )}
        </AppLayout>
    );
}
